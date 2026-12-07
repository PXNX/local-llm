"""Prepare verified Unsloth GGUF shards (UD-IQ4_XS or UD-IQ3_XXS) with Strata v0.2.26 tools."""
import argparse
import json
import subprocess
import sys
from pathlib import Path

import psutil


def detected_vram_gb():
    total_mib = subprocess.run(
        ["nvidia-smi", "--query-gpu=memory.total", "--format=csv,noheader,nounits"],
        capture_output=True, text=True, check=True).stdout.split()[0]
    return int(total_mib) / 1024


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--data-dir", type=Path, default=Path(__file__).parent / ".data")
    parser.add_argument("--quant", choices=("UD-IQ3_XXS", "UD-IQ4_XS"), default="UD-IQ3_XXS")
    parser.add_argument("--vram-gb", type=float, default=None, help="default: GPU 0 from nvidia-smi")
    parser.add_argument("--ram-gb", type=float, default=None, help="default: installed RAM")
    args = parser.parse_args()
    vram_gb = args.vram_gb or detected_vram_gb()
    ram_gb = args.ram_gb or psutil.virtual_memory().total / 1024**3
    print(f"Sizing for {vram_gb:.2f} GB VRAM and {ram_gb:.1f} GB RAM")
    root = args.data_dir.resolve()
    terminal = root / "source" / "terminal"
    sys.path.insert(0, str(terminal))
    from strata_control import qwen4_family

    weights = root / "weights"
    names = [f"Qwen4-35B-A3B-{args.quant}-0000{i}-of-00002.gguf" for i in (1, 2)]
    first, second = [weights / name for name in names]
    engine = root / "runtime" / "strata.exe"
    for file in (first, second, engine):
        if not file.is_file():
            parser.error(f"Missing {file}")
    tag = args.quant.removeprefix("UD-").lower().replace("_", "-")
    trunk = root / f"trunk-{tag}.gguf"
    pack = root / f"pack-{tag}"
    profile = root / "expert-profile.bin"
    draft = root / f"mtp-{tag}"

    def tool(script, *arguments):
        subprocess.run([sys.executable, str(terminal / "tools" / script),
                        *map(str, arguments)], check=True)

    if not trunk.exists():
        temporary = root / "trunk-building.gguf"
        tool("qwen4_split_gguf.py", "--gguf", first, "--out", temporary)
        temporary.replace(trunk)
    if not (pack / "native_experts.txt").exists() or not (pack / "tokenizer/vocab.json").exists():
        tool("iq_pack.py", "--gguf", trunk, "--out", pack, "--compat-bf16")
    qwen4_family.write_uniform_profile(profile)
    native_args = qwen4_family.gguf_engine_args(
        trunk, second, pack=pack, profile=profile, ctx=98304, kv="q4_0",
        vram_gb=vram_gb, ram_gb=ram_gb, backend="cuda",
    )
    if native_args[native_args.index("--kv") + 1] != "q4_0":
        raise RuntimeError("Requested q4_0 KV was not selected")
    base = {
        "exe": str(engine), "args": native_args, "cwd": str(terminal),
        "tokenizer": str(pack / "tokenizer"), "model_name": "qwen4-local",
        "arch": "qwen4exp_q4_lite", "drafting": "off", "thinking": "off",
        "effort": "off", "host": "127.0.0.1", "port": 18094,
        "lib_dirs": [str(engine.parent)],
    }
    (root / "pi.json").write_text(json.dumps(
        dict(base, log=str(root / "pi-engine.log")), indent=2), encoding="utf-8")
    for label, context, port in (("128k", 131072, 18097), ("272k", 278528, 18099)):
        context_args = native_args.copy()
        context_args[context_args.index("--max-context") + 1] = str(context)
        config = dict(base, args=context_args, port=port,
                      log=str(root / f"pi-{label}-engine.log"))
        (root / f"pi-{label}.json").write_text(json.dumps(config, indent=2), encoding="utf-8")
    if not (draft / "dense.txt").exists() or not (draft / "experts.txt").exists():
        tool("qwen4_mtp_rt.py", "--gguf", first, "--out", draft, "--experts", "native")
    mtp_args = native_args.copy()
    mtp_args[mtp_args.index("--prefill") + 1] = "2048"
    mtp = dict(base, args=mtp_args, model_name=qwen4_family.model_key(args.quant),
               aliases=["qwen4-local"], qwen4_mtp=str(draft), qwen4_mtp_mode="on",
               qwen4_mtp_spec=2, log=str(root / "mtp-engine.log"))
    (root / "long-prompt-mtp.json").write_text(json.dumps(mtp, indent=2), encoding="utf-8")


if __name__ == "__main__":
    main()

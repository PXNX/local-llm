# Qwen4-35B-A3B on Strata (RTX 3060 Laptop, 6 GB)

Local OpenAI/Anthropic-compatible server for Qwen4-35B-A3B using the [Strata](https://github.com/Niko1221/Strata) engine, adapted from the recipe in [ebelo/Qwen4-35B-A3B-GGUF-RTX-PRO-1000-8GB `strata/`](https://github.com/ebelo/Qwen4-35B-A3B-GGUF-RTX-PRO-1000-8GB/blob/main/strata/README.md).

> **Status: not installed on this machine.** Checked 2026-12-23: `%USERPROFILE%\Qwen4-Strata` does not exist here (this box has an RTX 2060, not the 3060 Laptop below), so nothing is set up right now. The setup and measurements below are from the machine described in the table. While it runs it takes all of the GPU (~5.4 of 6 GB), about 17 GB of RAM and most CPU cores, so the laptop is sluggish. Start it only when you need it, and stop it with Ctrl+C or by closing the window.

## This machine vs. the recipe

| | Recipe | This laptop |
|---|---|---|
| GPU | RTX PRO 1000, 8 GB | RTX 3060 Laptop, 6 GB (sm_86, iGPU drives the display) |
| RAM | 64 GB | 31.4 GB |
| CPU | - | Ryzen 9 5900HX, 8C/16T |
| Quant | UD-IQ4_XS (20.5 GB + 11.5 GB) | **UD-IQ3_XXS** (17.2 GB + 11.5 GB) |
| Python | 3.12 | 3.12.10 (installed with `py install 3.12`, 3.15 stays the default) |

What changed relative to the recipe:

1. **Smaller quant.** Strata's Qwen4 GGUF path accepts only `UD-Q4_K_XL`, `UD-IQ4_XS` and `UD-IQ3_XXS` (`strata_control/qwen4_family.py`, `GGUF_QUANTS`). UD-IQ3_XXS is the smallest supported one. Strata's own quality probe against BF16 gives top-1 0.964 / KL 0.034, against 0.971 / 0.021 for UD-IQ4_XS. The 2-bit and 1-bit Unsloth quants are not supported by that engine.
2. **`prepare.py` sizes for the real hardware.** The upstream script hard-codes 8 GB VRAM and 63.4 GB RAM. The patched copy in [`config/strata/prepare.py`](../config/strata/prepare.py) reads VRAM from `nvidia-smi` and RAM from `psutil`, and takes `--quant` (default `UD-IQ3_XXS`) plus optional `--vram-gb` / `--ram-gb` overrides. On this laptop Strata picks `--kv-resident 8192` (the recipe used 16384): older KV pages stream to pinned RAM so VRAM stays free for the expert cache.
3. **Server only, no Pi/WSL.** The recipe's Pi agent bridge runs from WSL. There is no WSL distro here (only the Podman machine), so that part was skipped. Clients talk to the server on Windows loopback directly.

The runtime archive includes sm_86 kernels (`BUILD.json`: archs 75, 86, 89, 120), and driver 621.24 supports CUDA 13.

## Smaller Qwen4 models

There is no smaller Qwen4 to switch to. Strata v0.2.26 knows exactly one Qwen4 family, Qwen4-35B-A3B:

- `terminal/strata_control/qwen4_family.py` sets `FAMILY = "qwen4-35b-a3b"`, and every file it lists (`Compact`, `Balanced`, `Ultra` `.strata` builds, the PLE table, MTP, Vision, Loop) is for that model. The GGUF side is the same model in `UD-Q4_K_XL`, `UD-IQ4_XS` and `UD-IQ3_XXS`.
- `terminal/strata_control/qwen4_fit.py` is written around its geometry (40 layers, 256 experts, 10 full-attention layers, 2 KV heads of head_dim 256).
- `terminal/strata_cli/launch/catalog.py` has the single `qwen4-35b-a3b` entry.

So `config/strata/prepare.py` gets no model-size argument: there is nothing to pass. The smallest ways to run this model stay `UD-IQ3_XXS` (what this doc uses) or the `Compact` `.strata` build (11.49 GB, for 12-16 GB cards; `qwen4_fit.py` notes a 3060 runs it down to 6.5 GB of video memory with experts streamed from RAM or the drive). A smaller Qwen4 would need a new family module and an engine that supports its geometry, not another quant or profile.

Checked 2026-12-23 against the v0.2.26 tag of [Niko1221/Strata](https://github.com/Niko1221/Strata), because the local copy is not on this machine.

## Location

Everything lives in `%USERPROFILE%\Qwen4-Strata` (a clone of the ebelo repo), about 46 GB:

| Path under `strata\.data\` | What | Size |
|---|---|---|
| `weights\` | the two UD-IQ3_XXS shards (SHA-256 verified) | 27 GB |
| `trunk-iq3-xxs.gguf` | trunk view built by `prepare.py` | 16 GB |
| `pack-iq3-xxs\`, `mtp-iq3-xxs\` | engine pack and MTP drafter | 1.3 GB |
| `runtime\` | `strata-q4-lite-0.1.74-windows-x86_64-cuda-cuda13` | 0.9 GB |
| `source\` | Strata v0.2.26 source (the Python server) | 0.2 GB |
| `venv\` | Python 3.12 venv with `terminal/requirements.txt` | 0.1 GB |
| `pi.json`, `pi-128k.json`, `pi-272k.json`, `long-prompt-mtp.json` | profile configs written by `prepare.py` | - |

It is outside `MODELS_DIR` because the Strata layout expects everything under `strata\.data`. `prepare.py --data-dir` and `Start-Strata.ps1 -DataDir` can point elsewhere if it should move.

## Set up from scratch

PowerShell, about 46 GB free on the target drive:

```powershell
py install 3.12
git clone --depth 1 https://github.com/ebelo/Qwen4-35B-A3B-GGUF-RTX-PRO-1000-8GB.git $env:USERPROFILE\Qwen4-Strata
cd $env:USERPROFILE\Qwen4-Strata
New-Item -ItemType Directory -Force strata/.data/runtime,strata/.data/weights
git clone --depth 1 --branch v0.2.26 https://github.com/Niko1221/Strata.git strata/.data/source
py -V:3.12 -m venv strata/.data/venv
$py = (Resolve-Path strata/.data/venv/Scripts/python.exe).Path
& $py -m pip install -r strata/.data/source/terminal/requirements.txt
Copy-Item C:\dev\OLD\local-llm\config\strata\prepare.py strata\prepare.py -Force
```

Downloads (check the hashes before use):

| File | Source | SHA-256 |
|---|---|---|
| `strata-q4-lite-0.1.74-windows-x86_64-cuda-cuda13.tar.gz` | [Strata v0.2.26 release](https://github.com/Niko1221/Strata/releases/tag/v0.2.26) | `11ed1b77d2142d684bb708d76c8168f39290473fb99845c8091d799025c708dd` |
| `Qwen4-35B-A3B-UD-IQ3_XXS-00001-of-00002.gguf` | [unsloth/Qwen4-35B-A3B-GGUF `UD-IQ3_XXS/`](https://huggingface.co/unsloth/Qwen4-35B-A3B-GGUF/tree/main/UD-IQ3_XXS) | `5dd9d1b30830d9573649aa1d2d2e5a6533e2f6c8eba27bd6e042c6a2adb50ecb` |
| `Qwen4-35B-A3B-UD-IQ3_XXS-00002-of-00002.gguf` | same folder (identical bytes to every quant's shard 2: the PLE table) | `419b93856e79a6f2338160d98d3b6b75042c57786af92c3010405b7b808dc4b4` |

```bash
cd ~/Qwen4-Strata/strata/.data
curl -fL -C - -o runtime.tar.gz https://github.com/Niko1221/Strata/releases/download/v0.2.26/strata-q4-lite-0.1.74-windows-x86_64-cuda-cuda13.tar.gz
tar -xzf runtime.tar.gz -C runtime && rm runtime.tar.gz
cd weights
for i in 1 2; do n=Qwen4-35B-A3B-UD-IQ3_XXS-0000$i-of-00002.gguf; curl -fL -C - -o $n "https://huggingface.co/unsloth/Qwen4-35B-A3B-GGUF/resolve/main/UD-IQ3_XXS/$n"; done
sha256sum *.gguf
```

Then build the trunk view, pack and drafter (a few minutes, heavy disk use):

```powershell
& $py strata/prepare.py            # UD-IQ3_XXS, sizes from nvidia-smi / installed RAM
```

## Run

```powershell
cd $env:USERPROFILE\Qwen4-Strata
$py = (Resolve-Path strata/.data/venv/Scripts/python.exe).Path
.\strata\Start-Strata.ps1 -Python $py -Profile Pi128K
```

The first start takes about 30 s: experts load into RAM and 1.1 GB of them go to the GPU expert cache. It is ready when it prints `ready: http://127.0.0.1:18097/v1`. Model alias: `qwen4-local`. Endpoints: OpenAI `/v1/chat/completions`, Anthropic `/v1/messages`, browser chat at `http://127.0.0.1:18097/`.

| Profile | Context | Port | Note |
|---|---:|---:|---|
| `Pi` | 98,304 | 18094 | |
| `Pi128K` | 131,072 | 18097 | **used for the tests below** |
| `Pi272K` (script default) | 278,528 | 18099 | more pinned RAM for KV; tight with 31 GB |
| `LongPromptMtp` | 98,304 | 18094 | neural MTP drafting, prefill chunk 2048 |

Run only one profile at a time.

## Measured (2026-12-07, Pi128K, UD-IQ3_XXS)

| Test | Result |
|---|---|
| Short chat, decode | 9.6-9.8 tok/s warm (8.9 cold) |
| Short prompt read | ~11 tok/s (tiny prompts, dominated by fixed overhead) |
| `strata/benchmark-chat.py` (73,012-token prompt, 3 hidden codes) | prefill 357.7 tok/s (204 s), decode 5.9 tok/s, **all 3 codes retrieved in order** |
| VRAM | ~5.4 of 6 GB used, 614 MiB free after load |

For comparison, the recipe's RTX PRO 1000 8 GB with UD-IQ4_XS at 98K: 725 tok/s prefill, 7.0 tok/s decode on the same prompt.

Reproduce the benchmark while the server runs: `& $py strata/benchmark-chat.py LABEL --port 18097`.

## Open points

- **A ~3.5-bit quant** mentioned on Twitter was not tried yet. The candidate among Unsloth's files is `UD-IQ3_S` (18.3 GB shard 1), but Strata v0.2.26 does not list it as a Qwen4 GGUF build, so `prepare.py` would need it added and the engine may reject it. Find the exact source before downloading.
- **Lighter running.** Options to try: the `Pi` profile (smaller KV), lowering `--prompt-cache` / `--conversation-cache-mib` in the profile JSON to give RAM back, or `--vram-elastic` so the server can return VRAM between requests.
- **Pi / OpenCode integration** is not wired up. Point a client at `http://127.0.0.1:18097/v1` with model `qwen4-local`.

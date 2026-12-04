#!/usr/bin/env python3
"""Media QA / delivery checks using ffprobe/ffmpeg. Produces JSON and Markdown reports."""
import argparse, json, shutil, subprocess, sys, time
from pathlib import Path

def run(cmd, timeout=120):
    try:
        r = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout)
        return r.returncode, r.stdout, r.stderr
    except Exception as e:
        return 1, "", str(e)

def ffprobe(path):
    ff = shutil.which("ffprobe")
    if not ff:
        return None, "ffprobe not found on PATH"
    code, out, err = run([ff, "-v", "error", "-print_format", "json", "-show_format", "-show_streams", str(path)])
    if code != 0:
        return None, err.strip() or "ffprobe failed"
    try:
        return json.loads(out), None
    except Exception as e:
        return None, f"ffprobe json parse failed: {e}"

def parse_loudness(stderr):
    # parse loudnorm/volumedetect simple hints
    info = {}
    for line in stderr.splitlines():
        line=line.strip()
        if "mean_volume:" in line: info["mean_volume"] = line.split("mean_volume:")[-1].strip()
        if "max_volume:" in line: info["max_volume"] = line.split("max_volume:")[-1].strip()
    return info

def check_file(path, args):
    p = Path(path)
    res = {"file": str(p), "exists": p.exists(), "checks": [], "ok": True}
    def add(name, status, detail="", value=None):
        res["checks"].append({"name": name, "status": status, "detail": detail, "value": value})
        if status == "fail": res["ok"] = False
    if not p.exists():
        add("exists", "fail", "file not found")
        return res
    size = p.stat().st_size
    add("file_size", "warn" if size == 0 else "pass", f"{size} bytes", size)
    meta, err = ffprobe(p)
    if err:
        add("ffprobe", "fail", err)
        return res
    fmt = meta.get("format", {})
    streams = meta.get("streams", [])
    duration = float(fmt.get("duration", 0) or 0)
    add("duration", "warn" if duration <= 0 else "pass", f"{duration:.2f}s", duration)
    vstreams = [s for s in streams if s.get("codec_type")=="video"]
    astreams = [s for s in streams if s.get("codec_type")=="audio"]
    add("video_stream", "pass" if vstreams else "warn", f"{len(vstreams)} video stream(s)", len(vstreams))
    add("audio_stream", "pass" if astreams else "warn", f"{len(astreams)} audio stream(s)", len(astreams))
    if vstreams:
        v=vstreams[0]
        w=int(v.get("width",0) or 0); h=int(v.get("height",0) or 0)
        add("resolution", "warn" if w==0 or h==0 else "pass", f"{w}x{h}", {"w":w,"h":h})
        fps = v.get("avg_frame_rate","0/1")
        try:
            n,d=fps.split('/')
            fpsv=float(n)/float(d) if float(d) else 0.0
        except Exception:
            fpsv=0.0
        add("fps", "warn" if fpsv<=0 else "pass", f"{fpsv:.2f}", fpsv)
        codec=v.get("codec_name","")
        add("video_codec", "pass", codec, codec)
    if astreams:
        a=astreams[0]
        add("audio_codec", "pass", a.get("codec_name",""), a.get("codec_name",""))
        add("sample_rate", "pass", str(a.get("sample_rate","")), a.get("sample_rate"))
    # loudness/silence via ffmpeg volumedetect
    ff = shutil.which("ffmpeg")
    if ff and astreams:
        code, out, err = run([ff, "-hide_banner", "-nostats", "-i", str(p), "-af", "volumedetect", "-f", "null", "-"], timeout=max(60, int(duration)+30))
        loud = parse_loudness(err)
        if loud:
            detail = ", ".join(f"{k}={v}" for k,v in loud.items())
            status = "pass"
            try:
                maxv = float(loud.get("max_volume","0 dB").replace("dB","").strip())
                if maxv > -1.0: status = "warn"
            except Exception:
                pass
            add("volume", status, detail, loud)
        # silence detect
        code, out, err = run([ff, "-hide_banner", "-nostats", "-i", str(p), "-af", "silencedetect=noise=-35dB:d=1.0", "-f", "null", "-"], timeout=max(60, int(duration)+30))
        silences = err.count("silence_start")
        add("silence", "warn" if silences>0 else "pass", f"{silences} silence segment(s) >=1.0s at -35dB", silences)
    # black frame detect (short sample)
    if ff and vstreams and duration>0:
        sample = min(20.0, duration)
        code, out, err = run([ff, "-hide_banner", "-nostats", "-t", str(sample), "-i", str(p), "-vf", "blackdetect=d=0.5:pix_th=0.10", "-an", "-f", "null", "-"], timeout=120)
        blacks = err.count("black_start")
        add("black_frames", "warn" if blacks>0 else "pass", f"{blacks} black segment(s) in first {sample:.0f}s", blacks)
    return res

def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("inputs", nargs="*", help="media files to check")
    ap.add_argument("--input", action="append", default=[], help="media file (repeatable)")
    ap.add_argument("--out", default="", help="output folder for reports")
    ap.add_argument("--strict", action="store_true", help="exit 1 if any warning/fail")
    args = ap.parse_args()
    files = []
    for f in args.inputs + args.input:
        if f and f.strip(): files.append(f.strip())
    if not files:
        ap.error("provide at least one input file")
    out_dir = Path(args.out) if args.out else Path(__file__).resolve().parent / "out"
    out_dir.mkdir(parents=True, exist_ok=True)
    report = {"created_at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()), "files": [], "ok": True}
    for f in files:
        r = check_file(f, args)
        report["files"].append(r)
        if not r["ok"]: report["ok"] = False
        status = "OK" if r["ok"] else "ISSUES"
        print(f"[qa] {status}: {f}")
        for c in r["checks"]:
            if c["status"] != "pass":
                print(f"  - {c['status']}: {c['name']} - {c['detail']}")
    json_path = out_dir / "qa_report.json"
    md_path = out_dir / "qa_report.md"
    json_path.write_text(json.dumps(report, indent=2, ensure_ascii=False), encoding="utf-8")
    lines = [f"# Media QA Report", "", f"Created: {report['created_at']}", ""]
    for f in report["files"]:
        lines += [f"## {f['file']}", "", f"Overall: {'OK' if f['ok'] else 'ISSUES'}", ""]
        for c in f["checks"]:
            lines.append(f"- **{c['status'].upper()}** `{c['name']}`: {c['detail']}")
        lines.append("")
    md_path.write_text("\n".join(lines), encoding="utf-8")
    print(f"[qa] wrote {json_path}")
    print(f"[qa] wrote {md_path}")
    if args.strict and (not report["ok"] or any(c["status"]=="warn" for f in report["files"] for c in f["checks"])):
        return 1
    return 0


# Prefer Rust service when available
def _try_rust():
    import os, subprocess, sys
    root = Path(__file__).resolve().parents[2]
    for rel in [r"tools\target\release\local-llm-tools.exe", r"tools\target\debug\local-llm-tools.exe", r"tools\target\release\local-llm-tools", r"tools\target\debug\local-llm-tools"]:
        exe = root / rel
        if exe.exists():
            cmd = [str(exe), "media-qa"] + sys.argv[1:]
            raise SystemExit(subprocess.call(cmd))

if __name__ == "__main__":
    _try_rust()
    sys.exit(main())

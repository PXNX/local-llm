#!/usr/bin/env python3
"""Mix voiceover + music bed + optional SFX with ducking, fades, and loudness normalization."""
import argparse, json, shutil, subprocess, sys
from pathlib import Path

def run(cmd):
    r = subprocess.run(cmd, capture_output=True, text=True)
    return r.returncode, r.stdout, r.stderr

def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--voice", required=True, help="main voiceover/speech audio")
    ap.add_argument("--music", default="", help="background music bed")
    ap.add_argument("--sfx", action="append", default=[], help="extra SFX/audio layer (repeatable)")
    ap.add_argument("--out", default="", help="output file or folder")
    ap.add_argument("--format", choices=["mp3","wav","m4a"], default="mp3")
    ap.add_argument("--music-volume", type=float, default=0.20, help="music volume before ducking (0-1)")
    ap.add_argument("--duck", type=float, default=8.0, help="ducking amount (sidechaincompress ratio-ish via threshold)")
    ap.add_argument("--fade-in", type=float, default=0.5)
    ap.add_argument("--fade-out", type=float, default=1.0)
    ap.add_argument("--loudnorm", action="store_true", help="apply EBU R128 loudnorm to final mix")
    args = ap.parse_args()

    ff = shutil.which("ffmpeg")
    if not ff:
        print("ffmpeg not found on PATH", file=sys.stderr)
        return 2
    voice = Path(args.voice)
    if not voice.exists():
        print(f"voice not found: {voice}", file=sys.stderr)
        return 2
    out = Path(args.out) if args.out else Path(__file__).resolve().parent / "out" / f"mix.{args.format}"
    if out.is_dir() or str(args.out).endswith(("/", "\\")) or (not out.suffix and args.out):
        out.mkdir(parents=True, exist_ok=True)
        out = out / f"mix.{args.format}"
    out.parent.mkdir(parents=True, exist_ok=True)

    inputs = ["-i", str(voice)]
    filter_parts = ["[0:a]asetpts=N/SR/TB,volume=1.0[voice]"]
    mix_inputs = ["[voice]"]
    next_idx = 1
    if args.music:
        music = Path(args.music)
        if not music.exists():
            print(f"music not found: {music}", file=sys.stderr)
            return 2
        inputs = inputs + ["-stream_loop", "-1", "-i", str(music)]
        filter_parts.append(f"[1:a]asetpts=N/SR/TB,volume={max(0.0,min(2.0,args.music_volume))}[musicpre]")
        filter_parts.append(f"[musicpre][voice]sidechaincompress=threshold=0.03:ratio={max(1.5,args.duck)}:attack=20:release=250:makeup=1[musicduck]")
        mix_inputs.append("[musicduck]")
        next_idx = 2
    sfx_count = 0
    for sfx in args.sfx:
        sp = Path(sfx)
        if not sp.exists():
            print(f"sfx not found: {sp}", file=sys.stderr)
            return 2
        inputs += ["-i", str(sp)]
        filter_parts.append(f"[{next_idx}:a]asetpts=N/SR/TB[sfx{sfx_count}]")
        mix_inputs.append(f"[sfx{sfx_count}]")
        next_idx += 1
        sfx_count += 1
    n = len(mix_inputs)
    filter_parts.append(f"{''.join(mix_inputs)}amix=inputs={n}:duration=first:dropout_transition=2[mix]")
    af = "[mix]"
    if args.fade_in > 0 or args.fade_out > 0:
        # fade out needs duration; get from voice
        code, outp, err = run([shutil.which("ffprobe") or "ffprobe","-v","error","-show_entries","format=duration","-of","default=nw=1:nk=1",str(voice)])
        try: dur=float(outp.strip())
        except Exception: dur=0.0
        filters=[]
        if args.fade_in>0: filters.append(f"afade=t=in:st=0:d={args.fade_in}")
        if args.fade_out>0 and dur>args.fade_out: filters.append(f"afade=t=out:st={max(0.0,dur-args.fade_out)}:d={args.fade_out}")
        if filters:
            filter_parts.append(f"{af}{','.join(filters)}[faded]"); af="[faded]"
    if args.loudnorm:
        filter_parts.append(f"{af}loudnorm=I=-16:TP=-1.5:LRA=11[out]")
        af="[out]"
    else:
        filter_parts.append(f"{af}anull[out]")
        af="[out]"

    cmd = [ff, "-y"] + inputs + ["-filter_complex", ";".join(filter_parts), "-map", af]
    if args.format == "mp3":
        cmd += ["-c:a","libmp3lame","-b:a","192k"]
    elif args.format == "m4a":
        cmd += ["-c:a","aac","-b:a","192k"]
    else:
        cmd += ["-c:a","pcm_s16le"]
    cmd += [str(out)]
    print("[mix]", " ".join(cmd[:12]), "...")
    code, outp, err = run(cmd)
    if code != 0:
        print(err[-2000:], file=sys.stderr)
        return 1
    meta = {"voice": str(voice), "music": args.music, "sfx": args.sfx, "out": str(out), "format": args.format}
    out.with_suffix(".json").write_text(json.dumps(meta, indent=2), encoding="utf-8")
    print(f"[done] {out}")
    return 0

if __name__ == "__main__":
    sys.exit(main())

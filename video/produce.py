import argparse, json, shutil, subprocess, tempfile, textwrap
from pathlib import Path

def run(cmd):
    print("+", " ".join(cmd), flush=True)
    subprocess.run(cmd, check=True)

def load_kit(path):
    if not path: return {}
    p = Path(path)
    if not p.is_file(): return {}
    try: return json.loads(p.read_text(encoding="utf-8"))
    except Exception: return {}

def color(k, d):
    c = (k or d).lstrip("#")
    if len(c)==6: return "0x"+c
    return d

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--template", default="promo")
    ap.add_argument("--title", default="")
    ap.add_argument("--script-text", default="")
    ap.add_argument("--hook", default="")
    ap.add_argument("--cta", default="")
    ap.add_argument("--brand-kit", default="")
    ap.add_argument("--media", action="append", default=[])
    ap.add_argument("--logo", default="")
    ap.add_argument("--music", default="")
    ap.add_argument("--voiceover", default="")
    ap.add_argument("--aspect", default="16:9")
    ap.add_argument("--duration", type=int, default=30)
    ap.add_argument("--subtitles", action="store_true")
    ap.add_argument("--watermark", action="store_true")
    ap.add_argument("--out", default="")
    args = ap.parse_args()

    ffmpeg = shutil.which("ffmpeg")
    if not ffmpeg:
        raise SystemExit("ffmpeg not found in PATH")
    kit = load_kit(args.brand_kit)
    colors = kit.get("colors", {})
    bg = color(colors.get("background"), "0x0B1020")
    fg = colors.get("text", "#F8FAFC")
    accent = colors.get("accent", "#22D3EE")
    logo = args.logo or kit.get("logo", "")
    wm = args.watermark or kit.get("defaults", {}).get("watermark_enabled", False)
    outdir = Path(args.out) if args.out else Path(__file__).resolve().parent / "out" / "producer"
    outdir.mkdir(parents=True, exist_ok=True)
    W,H = {"16:9":(1920,1080),"9:16":(1080,1920),"1:1":(1080,1080)}.get(args.aspect,(1920,1080))
    dur = max(5, int(args.duration))

    with tempfile.TemporaryDirectory() as td:
        td = Path(td)
        # background
        bgvid = td/"bg.mp4"
        media = [m for m in args.media if m and Path(m).exists()]
        if media and Path(media[0]).suffix.lower() in {".mp4",".mov",".mkv",".webm"}:
            run([ffmpeg,"-y","-i",media[0],"-t",str(dur),"-vf",f"scale={W}:{H}:force_original_aspect_ratio=increase,crop={W}:{H},format=yuv420p","-an","-c:v","libx264","-preset","veryfast","-crf","20",str(bgvid)])
        elif media and Path(media[0]).suffix.lower() in {".png",".jpg",".jpeg",".webp"}:
            run([ffmpeg,"-y","-loop","1","-i",media[0],"-t",str(dur),"-vf",f"scale={W}:{H}:force_original_aspect_ratio=increase,crop={W}:{H},format=yuv420p","-c:v","libx264","-preset","veryfast","-crf","20",str(bgvid)])
        else:
            run([ffmpeg,"-y","-f","lavfi","-i",f"color=c={bg}:s={W}x{H}:d={dur}","-vf","format=yuv420p","-c:v","libx264","-preset","veryfast","-crf","20",str(bgvid)])

        # text overlays via drawtext - write to temp file for safety
        def esc(t):
            return t.replace("\\","\\\\").replace(":","\\:").replace("'","\\'").replace("%","\\%").replace("\n","\\n")
        title = esc((args.title or kit.get("name") or args.template.title()).strip())
        hook = esc((args.hook or "").strip())
        body = esc("\n".join(textwrap.wrap(args.script_text.strip(), width=42))[:500])
        cta = esc((args.cta or kit.get("cta") or "").strip())
        handle = esc((kit.get("handle") or "").strip())
        filters = [f"[0:v]format=yuv420p"]
        last = "v0"
        # title
        filters.append(f"[v0]drawtext=text='{title}':fontcolor={fg}:fontsize={int(H*0.07)}:x=(w-text_w)/2:y=h*0.12:box=1:boxcolor=black@0.35:boxborderw=20[{ 'v1'}]")
        last='v1'
        n=2
        if hook:
            filters.append(f"[{last}]drawtext=text='{hook}':fontcolor={accent}:fontsize={int(H*0.045)}:x=(w-text_w)/2:y=h*0.22:box=1:boxcolor=black@0.25:boxborderw=14[v{n}]"); last=f'v{n}'; n+=1
        if body:
            filters.append(f"[{last}]drawtext=text='{body}':fontcolor={fg}:fontsize={int(H*0.035)}:x=(w-text_w)/2:y=h*0.40:line_spacing=10:box=1:boxcolor=black@0.20:boxborderw=16[v{n}]"); last=f'v{n}'; n+=1
        if cta:
            filters.append(f"[{last}]drawtext=text='{cta}':fontcolor={accent}:fontsize={int(H*0.045)}:x=(w-text_w)/2:y=h*0.82:box=1:boxcolor=black@0.35:boxborderw=16[v{n}]"); last=f'v{n}'; n+=1
        if handle:
            filters.append(f"[{last}]drawtext=text='{handle}':fontcolor={fg}:fontsize={int(H*0.03)}:x=w-tw-40:y=h*0.92[v{n}]"); last=f'v{n}'; n+=1

        cmd = [ffmpeg,'-y','-i',str(bgvid)]
        filter_complex = ';'.join(filters)
        vout = td/'v.mp4'
        # add logo/watermark if provided
        if wm and logo and Path(logo).exists():
            cmd += ['-i', logo]
            filter_complex += f";[1:v]scale={int(W*0.12)}:-1[lg];[{last}][lg]overlay=W-w-30:30[vout]"
            last='vout'
        else:
            filter_complex += f";[{last}]copy[vout]"
        cmd += ['-filter_complex', filter_complex, '-map','[vout]']
        # audio: voiceover preferred, else music
        audio = args.voiceover if args.voiceover and Path(args.voiceover).exists() else (args.music if args.music and Path(args.music).exists() else "")
        if audio:
            cmd += ['-i', audio, '-map','2:a:0','-shortest','-c:a','aac','-b:a','192k']
        else:
            cmd += ['-f','lavfi','-i','anullsrc=r=44100:cl=stereo','-map','1:a:0','-shortest','-c:a','aac','-b:a','192k']
        cmd += ['-t',str(dur),'-c:v','libx264','-preset','veryfast','-crf','20','-pix_fmt','yuv420p',str(vout)]
        run(cmd)

        safe_title = "".join(c for c in (args.title or args.template) if c.isalnum() or c in ' -_').strip().replace(' ','_')[:60] or 'video'
        out = outdir / f"{safe_title}.mp4"
        shutil.move(str(vout), str(out))
        # write manifest
        manifest = {"template":args.template,"title":args.title,"output":str(out),"brand_kit":args.brand_kit,"aspect":args.aspect,"duration":dur}
        (outdir / f"{safe_title}.json").write_text(json.dumps(manifest, indent=2, ensure_ascii=False), encoding="utf-8")
        print(f"[videoprod] wrote {out}")

if __name__ == "__main__":
    main()

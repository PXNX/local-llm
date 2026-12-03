#!/usr/bin/env python3
"""Export a video into social media preset formats with optional captions/title/brand overlays."""
import argparse, json, shutil, subprocess, sys
from pathlib import Path

PRESETS = {
    'vertical': (1080, 1920),
    'square': (1080, 1080),
    'landscape': (1920, 1080),
    'portrait': (1080, 1350),
}


def run(cmd):
    r = subprocess.run(cmd, capture_output=True, text=True)
    return r.returncode, r.stdout, r.stderr


def ffprobe_size(path):
    ff = shutil.which('ffprobe')
    if not ff: return None, None
    code, out, err = run([ff,'-v','error','-select_streams','v:0','-show_entries','stream=width,height','-of','csv=p=0:s=x',str(path)])
    if code != 0: return None, None
    try:
        w,h = out.strip().split('x')[:2]
        return int(w), int(h)
    except Exception:
        return None, None


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--input', required=True)
    ap.add_argument('--preset', action='append', choices=list(PRESETS.keys()), help='output preset (repeatable)')
    ap.add_argument('--mode', choices=['crop','pad'], default='crop', help='crop to fill or pad to fit')
    ap.add_argument('--captions', default='', help='optional .srt/.ass to burn in')
    ap.add_argument('--title', default='', help='optional title card text (simple drawtext)')
    ap.add_argument('--brand-kit', default='', help='optional brand_kit.json')
    ap.add_argument('--out', default='')
    args = ap.parse_args()

    inp = Path(args.input)
    if not inp.exists():
        print(f'input not found: {inp}', file=sys.stderr); return 2
    ff = shutil.which('ffmpeg')
    if not ff:
        print('ffmpeg not found on PATH', file=sys.stderr); return 2
    presets = args.preset or ['vertical','square','landscape']
    out_dir = Path(args.out) if args.out else Path(__file__).resolve().parent/'out'
    out_dir.mkdir(parents=True, exist_ok=True)

    brand = {}
    if args.brand_kit and Path(args.brand_kit).exists():
        try: brand = json.loads(Path(args.brand_kit).read_text(encoding='utf-8'))
        except Exception: brand = {}
    handle = (brand.get('handle') or brand.get('name') or '').replace(':','\\:').replace("'","\\'")
    logo = brand.get('logo') or brand.get('watermark') or ''

    made=[]
    for name in presets:
        W,H = PRESETS[name]
        out = out_dir / f"{inp.stem}_{name}_{W}x{H}.mp4"
        vf = []
        if args.mode == 'crop':
            vf.append(f"scale={W}:{H}:force_original_aspect_ratio=increase,crop={W}:{H}")
        else:
            vf.append(f"scale={W}:{H}:force_original_aspect_ratio=decrease,pad={W}:{H}:(ow-iw)/2:(oh-ih)/2:black")
        if args.captions and Path(args.captions).exists():
            cap = str(Path(args.captions).resolve()).replace('\\','/').replace(':','\\:')
            vf.append(f"subtitles='{cap}'")
        if args.title:
            t = args.title.replace(':','\\:').replace("'","\\'")
            vf.append(f"drawtext=text='{t}':x=(w-text_w)/2:y=h*0.08:fontsize=48:fontcolor=white:box=1:boxcolor=black@0.45:boxborderw=12")
        if handle:
            vf.append(f"drawtext=text='{handle}':x=w-tw-40:y=h-th-40:fontsize=28:fontcolor=white:box=1:boxcolor=black@0.35:boxborderw=8")
        cmd = [ff,'-y','-i',str(inp)]
        if logo and Path(logo).exists():
            cmd += ['-i', str(logo)]
            filter_complex = f"[0:v]{','.join(vf)}[v0];[1:v]scale=iw*0.12:-1[lg];[v0][lg]overlay=W-w-30:30[v]"
            cmd += ['-filter_complex', filter_complex, '-map','[v]','-map','0:a?']
        else:
            cmd += ['-vf', ','.join(vf)]
        cmd += ['-c:v','libx264','-preset','medium','-crf','20','-c:a','aac','-b:a','160k','-movflags','+faststart',str(out)]
        print(f'[social] exporting {name} -> {out}')
        code, outp, err = run(cmd)
        if code != 0:
            print(err[-2000:], file=sys.stderr)
            return 1
        made.append(str(out))
    (out_dir/'social_exports.json').write_text(json.dumps({'input':str(inp),'outputs':made}, indent=2), encoding='utf-8')
    print(f'[done] {len(made)} exports in {out_dir}')
    return 0

if __name__ == '__main__':
    sys.exit(main())

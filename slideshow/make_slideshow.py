#!/usr/bin/env python3
"""Create a slideshow video from images with optional audio/music."""
import argparse, json, shutil, subprocess, sys, tempfile
from pathlib import Path

IMG={'.png','.jpg','.jpeg','.webp','.bmp'}


def run(cmd):
    r=subprocess.run(cmd,capture_output=True,text=True)
    return r.returncode, r.stdout, r.stderr


def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--input', action='append', default=[], help='image file or folder (repeatable)')
    ap.add_argument('--audio', default='', help='optional audio/music')
    ap.add_argument('--duration', type=float, default=3.0, help='seconds per image')
    ap.add_argument('--fps', type=int, default=30)
    ap.add_argument('--width', type=int, default=1920)
    ap.add_argument('--height', type=int, default=1080)
    ap.add_argument('--fit', choices=['contain','cover'], default='contain')
    ap.add_argument('--out', default='')
    args=ap.parse_args()

    ff=shutil.which('ffmpeg')
    if not ff: print('ffmpeg not found', file=sys.stderr); return 2
    inputs=[]
    for raw in args.input:
        p=Path(raw)
        if p.is_dir():
            for f in sorted(p.iterdir()):
                if f.suffix.lower() in IMG: inputs.append(f)
        elif p.is_file() and p.suffix.lower() in IMG:
            inputs.append(p)
    if not inputs:
        print('no images found', file=sys.stderr); return 2

    out_dir=Path(args.out) if args.out else Path(__file__).resolve().parent/'out'
    out_dir.mkdir(parents=True, exist_ok=True)
    out=out_dir/'slideshow.mp4'

    with tempfile.TemporaryDirectory() as td:
        td=Path(td)
        listfile=td/'list.txt'
        lines=[]
        dur=max(0.2,args.duration)
        for img in inputs:
            lines.append(f"file '{img.resolve().as_posix()}'")
            lines.append(f"duration {dur}")
        lines.append(f"file '{inputs[-1].resolve().as_posix()}'")
        listfile.write_text('\n'.join(lines), encoding='utf-8')

        W,H=args.width,args.height
        if args.fit=='cover':
            vf=f"scale={W}:{H}:force_original_aspect_ratio=increase,crop={W}:{H},format=yuv420p"
        else:
            vf=f"scale={W}:{H}:force_original_aspect_ratio=decrease,pad={W}:{H}:(ow-iw)/2:(oh-ih)/2:black,format=yuv420p"
        cmd=[ff,'-y','-f','concat','-safe','0','-i',str(listfile)]
        if args.audio and Path(args.audio).exists():
            cmd+=['-i',str(Path(args.audio).resolve())]
            cmd+=['-vf',vf,'-r',str(args.fps),'-c:v','libx264','-preset','medium','-crf','20','-c:a','aac','-shortest','-movflags','+faststart',str(out)]
        else:
            cmd+=['-vf',vf,'-r',str(args.fps),'-c:v','libx264','-preset','medium','-crf','20','-movflags','+faststart',str(out)]
        code, outp, err = run(cmd)
        if code!=0:
            print(err[-2000:], file=sys.stderr); return 1
    (out_dir/'slideshow.json').write_text(json.dumps({'images':[str(i) for i in inputs],'audio':args.audio,'output':str(out)}, indent=2), encoding='utf-8')
    print(f'[slideshow] wrote {out}')
    return 0

if __name__=='__main__':
    sys.exit(main())

#!/usr/bin/env python3
"""Resize/crop/rotate/flip/pad video with ffmpeg."""
import argparse, json, shutil, subprocess, sys
from pathlib import Path

def run(cmd):
    r=subprocess.run(cmd,capture_output=True,text=True)
    return r.returncode, r.stdout, r.stderr

def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--input', required=True)
    ap.add_argument('--width', type=int, default=0)
    ap.add_argument('--height', type=int, default=0)
    ap.add_argument('--fit', choices=['contain','cover','stretch'], default='contain')
    ap.add_argument('--rotate', choices=['0','90','180','270'], default='0')
    ap.add_argument('--flip-h', action='store_true')
    ap.add_argument('--flip-v', action='store_true')
    ap.add_argument('--crop', default='', help='w:h:x:y')
    ap.add_argument('--pad-color', default='black')
    ap.add_argument('--out', default='')
    args=ap.parse_args()
    inp=Path(args.input)
    if not inp.exists(): print(f'not found: {inp}', file=sys.stderr); return 2
    ff=shutil.which('ffmpeg')
    if not ff: print('ffmpeg not found', file=sys.stderr); return 2
    out_dir=Path(args.out) if args.out else Path(__file__).resolve().parent/'out'
    out_dir.mkdir(parents=True, exist_ok=True)
    out=out_dir/f"{inp.stem}_transform{inp.suffix}"
    vf=[]
    if args.crop:
        vf.append(f"crop={args.crop}")
    if args.width>0 and args.height>0:
        w,h=args.width,args.height
        if args.fit=='stretch': vf.append(f"scale={w}:{h}")
        elif args.fit=='cover': vf.append(f"scale={w}:{h}:force_original_aspect_ratio=increase,crop={w}:{h}")
        else: vf.append(f"scale={w}:{h}:force_original_aspect_ratio=decrease,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2:{args.pad_color}")
    elif args.width>0: vf.append(f"scale={args.width}:-2")
    elif args.height>0: vf.append(f"scale=-2:{args.height}")
    if args.rotate=='90': vf.append('transpose=1')
    elif args.rotate=='180': vf.append('transpose=1,transpose=1')
    elif args.rotate=='270': vf.append('transpose=2')
    if args.flip_h: vf.append('hflip')
    if args.flip_v: vf.append('vflip')
    if not vf: vf.append('null')
    cmd=[ff,'-y','-i',str(inp),'-vf',','.join(vf),'-c:v','libx264','-preset','medium','-crf','18','-c:a','copy','-movflags','+faststart',str(out)]
    code,_,err=run(cmd)
    if code!=0: print(err[-2000:], file=sys.stderr); return 1
    (out_dir/f"{inp.stem}_transform.json").write_text(json.dumps({'input':str(inp),'output':str(out),'vf':','.join(vf)},indent=2),encoding='utf-8')
    print(f'[transform] wrote {out}')
    return 0

if __name__=='__main__': sys.exit(main())

#!/usr/bin/env python3
"""Add text, image/logo overlay, or watermark to video."""
import argparse, json, shutil, subprocess, sys
from pathlib import Path

def run(cmd):
    r=subprocess.run(cmd,capture_output=True,text=True)
    return r.returncode, r.stdout, r.stderr

def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--input', required=True)
    ap.add_argument('--text', default='')
    ap.add_argument('--text-x', default='(w-text_w)/2')
    ap.add_argument('--text-y', default='h-th-40')
    ap.add_argument('--font-size', type=int, default=48)
    ap.add_argument('--font-color', default='white')
    ap.add_argument('--box', action='store_true', help='draw text box')
    ap.add_argument('--box-color', default='black@0.5')
    ap.add_argument('--image', default='', help='overlay image/logo')
    ap.add_argument('--image-x', default='W-w-20')
    ap.add_argument('--image-y', default='H-h-20')
    ap.add_argument('--image-scale', type=float, default=1.0)
    ap.add_argument('--image-opacity', type=float, default=1.0)
    ap.add_argument('--out', default='')
    args=ap.parse_args()
    inp=Path(args.input)
    if not inp.exists(): print(f'not found: {inp}', file=sys.stderr); return 2
    if not args.text and not args.image: print('provide --text or --image', file=sys.stderr); return 2
    ff=shutil.which('ffmpeg')
    if not ff: print('ffmpeg not found', file=sys.stderr); return 2
    out_dir=Path(args.out) if args.out else Path(__file__).resolve().parent/'out'
    out_dir.mkdir(parents=True, exist_ok=True)
    out=out_dir/f"{inp.stem}_overlay{inp.suffix}"
    cmd=[ff,'-y','-i',str(inp)]
    filters=[]
    last='[0:v]'
    if args.image:
        img=Path(args.image)
        if not img.exists(): print(f'not found: {img}', file=sys.stderr); return 2
        cmd+=['-i',str(img)]
        ov='[1:v]'
        pre=[]
        if args.image_scale!=1.0: pre.append(f"scale=iw*{args.image_scale}:ih*{args.image_scale}")
        if args.image_opacity<1.0: pre.append(f"format=rgba,colorchannelmixer=aa={args.image_opacity}")
        if pre: filters.append(f"{ov}{','.join(pre)}[ov]"); ov='[ov]'
        filters.append(f"{last}{ov}overlay={args.image_x}:{args.image_y}[v1]")
        last='[v1]'
    if args.text:
        # escape for drawtext
        txt=args.text.replace('\\','\\\\').replace(':','\\:').replace("'","\\'")
        draw=f"drawtext=text='{txt}':fontsize={args.font_size}:fontcolor={args.font_color}:x={args.text_x}:y={args.text_y}"
        if args.box: draw+=f":box=1:boxcolor={args.box_color}:boxborderw=12"
        filters.append(f"{last}{draw}[vout]")
        last='[vout]'
    if not filters:
        filters.append(f"{last}null[vout]"); last='[vout]'
    # ensure final label is [vout]
    if last!='[vout]':
        # rename last output
        filters[-1]=filters[-1].rsplit('[',1)[0]+'[vout]'
    cmd+=['-filter_complex',';'.join(filters),'-map','[vout]','-map','0:a?','-c:v','libx264','-preset','medium','-crf','18','-c:a','copy','-movflags','+faststart',str(out)]
    code,_,err=run(cmd)
    if code!=0: print(err[-2000:], file=sys.stderr); return 1
    (out_dir/f"{inp.stem}_overlay.json").write_text(json.dumps({'input':str(inp),'output':str(out)},indent=2),encoding='utf-8')
    print(f'[overlay] wrote {out}')
    return 0

if __name__=='__main__': sys.exit(main())

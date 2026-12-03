#!/usr/bin/env python3
"""Compare two videos side-by-side or stacked with labels."""
import argparse, shutil, subprocess, sys
from pathlib import Path


def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--a', required=True, help='first video')
    ap.add_argument('--b', required=True, help='second video')
    ap.add_argument('--mode', choices=['hstack','vstack'], default='hstack')
    ap.add_argument('--label-a', default='A')
    ap.add_argument('--label-b', default='B')
    ap.add_argument('--audio', choices=['a','b','none'], default='a')
    ap.add_argument('--out', default='')
    args=ap.parse_args()
    a,b=Path(args.a), Path(args.b)
    for p in [a,b]:
        if not p.exists(): print(f'not found: {p}', file=sys.stderr); return 2
    ff=shutil.which('ffmpeg')
    if not ff: print('ffmpeg not found', file=sys.stderr); return 2
    out_dir=Path(args.out) if args.out else Path(__file__).resolve().parent/'out'
    out_dir.mkdir(parents=True, exist_ok=True)
    out=out_dir/f'compare_{args.mode}.mp4'
    la=args.label_a.replace(':','\\:').replace("'","\\'")
    lb=args.label_b.replace(':','\\:').replace("'","\\'")
    if args.mode=='hstack':
        filter=f"[0:v]scale=960:-2,drawtext=text='{la}':x=20:y=20:fontsize=36:fontcolor=white:box=1:boxcolor=black@0.4:boxborderw=8[v0];[1:v]scale=960:-2,drawtext=text='{lb}':x=20:y=20:fontsize=36:fontcolor=white:box=1:boxcolor=black@0.4:boxborderw=8[v1];[v0][v1]hstack=inputs=2[v]"
    else:
        filter=f"[0:v]scale=1280:-2,drawtext=text='{la}':x=20:y=20:fontsize=36:fontcolor=white:box=1:boxcolor=black@0.4:boxborderw=8[v0];[1:v]scale=1280:-2,drawtext=text='{lb}':x=20:y=20:fontsize=36:fontcolor=white:box=1:boxcolor=black@0.4:boxborderw=8[v1];[v0][v1]vstack=inputs=2[v]"
    cmd=[ff,'-y','-i',str(a),'-i',str(b),'-filter_complex',filter,'-map','[v]']
    if args.audio=='a': cmd+=['-map','0:a?']
    elif args.audio=='b': cmd+=['-map','1:a?']
    else: cmd+=['-an']
    cmd+=['-c:v','libx264','-preset','medium','-crf','20','-c:a','aac','-b:a','160k','-movflags','+faststart',str(out)]
    r=subprocess.run(cmd,capture_output=True,text=True)
    if r.returncode!=0: print(r.stderr[-2000:], file=sys.stderr); return 1
    print(f'[compare] wrote {out}')
    return 0

if __name__=='__main__':
    sys.exit(main())

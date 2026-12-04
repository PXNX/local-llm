#!/usr/bin/env python3
"""Change video speed, reverse, or create boomerang-style output."""
import argparse, json, shutil, subprocess, sys
from pathlib import Path

def run(cmd):
    r=subprocess.run(cmd,capture_output=True,text=True)
    return r.returncode, r.stdout, r.stderr

def atempo_chain(factor):
    # atempo supports 0.5-2.0 per filter
    parts=[]
    f=factor
    while f > 2.0: parts.append('atempo=2.0'); f/=2.0
    while f < 0.5: parts.append('atempo=0.5'); f/=0.5
    parts.append(f'atempo={f:.5f}')
    return ','.join(parts)

def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--input', required=True)
    ap.add_argument('--speed', type=float, default=1.0)
    ap.add_argument('--reverse', action='store_true')
    ap.add_argument('--boomerang', action='store_true')
    ap.add_argument('--keep-audio', action='store_true', default=True)
    ap.add_argument('--mute', action='store_true')
    ap.add_argument('--out', default='')
    args=ap.parse_args()
    inp=Path(args.input)
    if not inp.exists(): print(f'not found: {inp}', file=sys.stderr); return 2
    ff=shutil.which('ffmpeg')
    if not ff: print('ffmpeg not found', file=sys.stderr); return 2
    if args.speed <= 0: print('speed must be > 0', file=sys.stderr); return 2
    out_dir=Path(args.out) if args.out else Path(__file__).resolve().parent/'out'
    out_dir.mkdir(parents=True, exist_ok=True)
    out=out_dir/f"{inp.stem}_speed{inp.suffix}"
    vfilters=[]
    afilters=[]
    if args.speed != 1.0:
        vfilters.append(f"setpts={1.0/args.speed}*PTS")
        if not args.mute: afilters.append(atempo_chain(args.speed))
    if args.reverse or args.boomerang:
        vfilters.append('reverse')
        if not args.mute: afilters.append('areverse')
    vf=','.join(vfilters) if vfilters else 'null'
    af=','.join(afilters) if afilters and not args.mute else None
    cmd=[ff,'-y','-i',str(inp)]
    if args.boomerang:
        # build forward+reverse
        fwd_v=[f"setpts={1.0/args.speed}*PTS"] if args.speed!=1.0 else []
        fwd_a=[atempo_chain(args.speed)] if args.speed!=1.0 and not args.mute else []
        rev_v=fwd_v+['reverse']; rev_a=fwd_a+(['areverse'] if not args.mute else [])
        fc=f"[0:v]{','.join(fwd_v) if fwd_v else 'null'},split[v1][v2];[v2]reverse[v2r];[v1][v2r]concat=n=2:v=1:a=0[v]"
        if not args.mute:
            fa_src=','.join(fwd_a) if fwd_a else 'anull'
            fc+=f";[0:a]{fa_src},asplit[a1][a2];[a2]areverse[a2r];[a1][a2r]concat=n=2:v=0:a=1[a]"
            cmd+=['-filter_complex',fc,'-map','[v]','-map','[a]','-c:v','libx264','-preset','medium','-crf','18','-c:a','aac']
        else:
            cmd+=['-filter_complex',fc,'-map','[v]','-an','-c:v','libx264','-preset','medium','-crf','18']
    else:
        cmd+=['-vf',vf]
        if af: cmd+=['-af',af,'-c:a','aac']
        elif args.mute: cmd+=['-an']
        else: cmd+=['-c:a','aac']
        cmd+=['-c:v','libx264','-preset','medium','-crf','18']
    cmd+=['-movflags','+faststart',str(out)]
    code,_,err=run(cmd)
    if code!=0: print(err[-2000:], file=sys.stderr); return 1
    (out_dir/f"{inp.stem}_speed.json").write_text(json.dumps({'input':str(inp),'speed':args.speed,'reverse':args.reverse,'boomerang':args.boomerang,'output':str(out)},indent=2),encoding='utf-8')
    print(f'[speed] wrote {out}')
    return 0

if __name__=='__main__': sys.exit(main())

#!/usr/bin/env python3
"""Trim/cut a video by start/end or duration, optional re-encode."""
import argparse, json, shutil, subprocess, sys
from pathlib import Path

def run(cmd):
    r=subprocess.run(cmd,capture_output=True,text=True)
    return r.returncode, r.stdout, r.stderr

def parse_time(v):
    v=v.strip()
    if not v: return None
    if ':' in v:
        parts=[float(x) for x in v.split(':')]
        if len(parts)==3: return parts[0]*3600+parts[1]*60+parts[2]
        if len(parts)==2: return parts[0]*60+parts[1]
    return float(v)

def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--input', required=True)
    ap.add_argument('--start', default='0', help='start time (sec or HH:MM:SS)')
    ap.add_argument('--end', default='', help='end time (sec or HH:MM:SS)')
    ap.add_argument('--duration', default='', help='duration (sec or HH:MM:SS)')
    ap.add_argument('--mode', choices=['fast','accurate'], default='accurate')
    ap.add_argument('--out', default='')
    args=ap.parse_args()
    inp=Path(args.input)
    if not inp.exists(): print(f'not found: {inp}', file=sys.stderr); return 2
    ff=shutil.which('ffmpeg')
    if not ff: print('ffmpeg not found', file=sys.stderr); return 2
    start=parse_time(args.start) or 0.0
    end=parse_time(args.end) if args.end else None
    dur=parse_time(args.duration) if args.duration else None
    if end is not None and dur is not None: print('use --end or --duration, not both', file=sys.stderr); return 2
    if end is not None: dur=max(0.0,end-start)
    out_dir=Path(args.out) if args.out else Path(__file__).resolve().parent/'out'
    out_dir.mkdir(parents=True, exist_ok=True)
    out=out_dir/f"{inp.stem}_trim{inp.suffix}"
    cmd=[ff,'-y']
    if args.mode=='fast':
        cmd+=['-ss',str(start)]
        cmd+=['-i',str(inp)]
        if dur is not None: cmd+=['-t',str(dur)]
        cmd+=['-c','copy','-movflags','+faststart',str(out)]
    else:
        cmd+=['-i',str(inp),'-ss',str(start)]
        if dur is not None: cmd+=['-t',str(dur)]
        cmd+=['-c:v','libx264','-preset','medium','-crf','18','-c:a','aac','-movflags','+faststart',str(out)]
    code,_,err=run(cmd)
    if code!=0: print(err[-2000:], file=sys.stderr); return 1
    (out_dir/f"{inp.stem}_trim.json").write_text(json.dumps({'input':str(inp),'start':start,'end':end,'duration':dur,'mode':args.mode,'output':str(out)},indent=2),encoding='utf-8')
    print(f'[trim] wrote {out}')
    return 0

if __name__=='__main__': sys.exit(main())

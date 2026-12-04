#!/usr/bin/env python3
"""Adjust video color/filters: brightness, contrast, saturation, gamma, fade, vignette, grayscale."""
import argparse, json, shutil, subprocess, sys
from pathlib import Path

def run(cmd):
    r=subprocess.run(cmd,capture_output=True,text=True)
    return r.returncode, r.stdout, r.stderr

def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--input', required=True)
    ap.add_argument('--brightness', type=float, default=0.0, help='-1..1')
    ap.add_argument('--contrast', type=float, default=1.0, help='0..3')
    ap.add_argument('--saturation', type=float, default=1.0, help='0..3')
    ap.add_argument('--gamma', type=float, default=1.0, help='0.1..10')
    ap.add_argument('--vignette', action='store_true')
    ap.add_argument('--grayscale', action='store_true')
    ap.add_argument('--fade-in', type=float, default=0.0)
    ap.add_argument('--fade-out', type=float, default=0.0)
    ap.add_argument('--duration', type=float, default=0.0, help='needed for fade-out; auto-probed if 0')
    ap.add_argument('--out', default='')
    args=ap.parse_args()
    inp=Path(args.input)
    if not inp.exists(): print(f'not found: {inp}', file=sys.stderr); return 2
    ff=shutil.which('ffmpeg'); ffprobe=shutil.which('ffprobe')
    if not ff: print('ffmpeg not found', file=sys.stderr); return 2
    dur=args.duration
    if dur<=0 and ffprobe:
        r=subprocess.run([ffprobe,'-v','error','-show_entries','format=duration','-of','default=nw=1:nk=1',str(inp)],capture_output=True,text=True)
        try: dur=float(r.stdout.strip())
        except: dur=0.0
    out_dir=Path(args.out) if args.out else Path(__file__).resolve().parent/'out'
    out_dir.mkdir(parents=True, exist_ok=True)
    out=out_dir/f"{inp.stem}_adjust{inp.suffix}"
    vf=[]
    eq_parts=[]
    if args.brightness!=0.0: eq_parts.append(f"brightness={args.brightness}")
    if args.contrast!=1.0: eq_parts.append(f"contrast={args.contrast}")
    if args.saturation!=1.0: eq_parts.append(f"saturation={args.saturation}")
    if args.gamma!=1.0: eq_parts.append(f"gamma={args.gamma}")
    if eq_parts: vf.append("eq="+":".join(eq_parts))
    if args.grayscale: vf.append('hue=s=0')
    if args.vignette: vf.append('vignette')
    if args.fade_in>0: vf.append(f"fade=t=in:st=0:d={args.fade_in}")
    if args.fade_out>0 and dur>0: vf.append(f"fade=t=out:st={max(0,dur-args.fade_out)}:d={args.fade_out}")
    if not vf: vf.append('null')
    af=[]
    if args.fade_in>0: af.append(f"afade=t=in:st=0:d={args.fade_in}")
    if args.fade_out>0 and dur>0: af.append(f"afade=t=out:st={max(0,dur-args.fade_out)}:d={args.fade_out}")
    cmd=[ff,'-y','-i',str(inp),'-vf',','.join(vf)]
    if af: cmd+=['-af',','.join(af),'-c:a','aac']
    else: cmd+=['-c:a','copy']
    cmd+=['-c:v','libx264','-preset','medium','-crf','18','-movflags','+faststart',str(out)]
    code,_,err=run(cmd)
    if code!=0: print(err[-2000:], file=sys.stderr); return 1
    (out_dir/f"{inp.stem}_adjust.json").write_text(json.dumps({'input':str(inp),'output':str(out),'vf':','.join(vf)},indent=2),encoding='utf-8')
    print(f'[adjust] wrote {out}')
    return 0

if __name__=='__main__': sys.exit(main())

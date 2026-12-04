#!/usr/bin/env python3
"""Audio edit: replace/mute/extract audio, volume, fade, normalize (ffmpeg)."""
import argparse, json, shutil, subprocess, sys
from pathlib import Path

def run(cmd):
    r=subprocess.run(cmd,capture_output=True,text=True)
    return r.returncode, r.stdout, r.stderr

def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--input', required=True)
    ap.add_argument('--audio', default='', help='replacement audio file')
    ap.add_argument('--mode', choices=['replace','mix','mute','extract'], default='replace')
    ap.add_argument('--volume', type=float, default=1.0)
    ap.add_argument('--audio-volume', type=float, default=1.0, help='volume for replacement/mix audio')
    ap.add_argument('--fade-in', type=float, default=0.0)
    ap.add_argument('--fade-out', type=float, default=0.0)
    ap.add_argument('--duration', type=float, default=0.0)
    ap.add_argument('--normalize', action='store_true')
    ap.add_argument('--out', default='')
    args=ap.parse_args()
    inp=Path(args.input)
    if not inp.exists(): print(f'not found: {inp}', file=sys.stderr); return 2
    ff=shutil.which('ffmpeg'); ffprobe=shutil.which('ffprobe')
    if not ff: print('ffmpeg not found', file=sys.stderr); return 2
    out_dir=Path(args.out) if args.out else Path(__file__).resolve().parent/'out'
    out_dir.mkdir(parents=True, exist_ok=True)
    dur=args.duration
    if dur<=0 and ffprobe:
        r=subprocess.run([ffprobe,'-v','error','-show_entries','format=duration','-of','default=nw=1:nk=1',str(inp)],capture_output=True,text=True)
        try: dur=float(r.stdout.strip())
        except: dur=0.0
    if args.mode=='extract':
        out=out_dir/f"{inp.stem}.m4a"
        cmd=[ff,'-y','-i',str(inp),'-vn','-c:a','aac',str(out)]
        code,_,err=run(cmd)
        if code!=0: print(err[-2000:], file=sys.stderr); return 1
        print(f'[audioedit] wrote {out}'); return 0
    out=out_dir/f"{inp.stem}_audio{inp.suffix}"
    af=[]
    if args.volume!=1.0: af.append(f"volume={args.volume}")
    if args.normalize: af.append('loudnorm')
    if args.fade_in>0: af.append(f"afade=t=in:st=0:d={args.fade_in}")
    if args.fade_out>0 and dur>0: af.append(f"afade=t=out:st={max(0,dur-args.fade_out)}:d={args.fade_out}")
    cmd=[ff,'-y','-i',str(inp)]
    if args.mode=='mute':
        cmd+=['-c:v','copy','-an','-movflags','+faststart',str(out)]
    elif args.mode in ('replace','mix'):
        if not args.audio or not Path(args.audio).exists(): print('provide --audio for replace/mix', file=sys.stderr); return 2
        cmd+=['-i',str(args.audio)]
        if args.mode=='replace':
            a_chain=[f"[1:a]volume={args.audio_volume}"]
            a_chain += [f.replace('volume=','volume=') for f in []]
            tail=[]
            if args.fade_in>0: tail.append(f"afade=t=in:st=0:d={args.fade_in}")
            if args.fade_out>0 and dur>0: tail.append(f"afade=t=out:st={max(0,dur-args.fade_out)}:d={args.fade_out}")
            if args.normalize: tail.append('loudnorm')
            chain=f"[1:a]volume={args.audio_volume}" + (","+','.join(tail) if tail else "") + "[aout]"
            cmd+=['-filter_complex',chain,'-map','0:v','-map','[aout]','-c:v','copy','-c:a','aac','-shortest','-movflags','+faststart',str(out)]
        else:
            tail=[]
            if args.volume!=1.0: tail.append(f"volume={args.volume}")
            if args.normalize: tail.append('loudnorm')
            if args.fade_in>0: tail.append(f"afade=t=in:st=0:d={args.fade_in}")
            if args.fade_out>0 and dur>0: tail.append(f"afade=t=out:st={max(0,dur-args.fade_out)}:d={args.fade_out}")
            left=f"[0:a]{','.join(tail) if tail else 'anull'}[a0]"
            right=f"[1:a]volume={args.audio_volume}[a1]"
            cmd+=['-filter_complex',f"{left};{right};[a0][a1]amix=inputs=2:duration=first:dropout_transition=2[aout]",'-map','0:v','-map','[aout]','-c:v','copy','-c:a','aac','-movflags','+faststart',str(out)]
    else:
        cmd+=['-c:v','copy','-c:a','aac',str(out)]
    code,_,err=run(cmd)
    if code!=0: print(err[-2000:], file=sys.stderr); return 1
    (out_dir/f"{inp.stem}_audio.json").write_text(json.dumps({'input':str(inp),'mode':args.mode,'output':str(out)},indent=2),encoding='utf-8')
    print(f'[audioedit] wrote {out}')
    return 0

if __name__=='__main__': sys.exit(main())

#!/usr/bin/env python3
"""Unified video editor: apply trim/speed/transform/adjust/overlay/audio in one render."""
import argparse, json, shutil, subprocess, sys, tempfile
from pathlib import Path

def run(cmd):
    r=subprocess.run(cmd,capture_output=True,text=True)
    return r.returncode, r.stdout, r.stderr

def parse_time(v):
    v=(v or '').strip()
    if not v: return None
    if ':' in v:
        parts=[float(x) for x in v.split(':')]
        if len(parts)==3: return parts[0]*3600+parts[1]*60+parts[2]
        if len(parts)==2: return parts[0]*60+parts[1]
    return float(v)

def ffprobe_dur(path):
    ff=shutil.which('ffprobe')
    if not ff: return 0.0
    r=subprocess.run([ff,'-v','error','-show_entries','format=duration','-of','default=nw=1:nk=1',str(path)],capture_output=True,text=True)
    try: return float(r.stdout.strip())
    except: return 0.0

def has_audio(path):
    ff=shutil.which('ffprobe')
    if not ff: return False
    r=subprocess.run([ff,'-v','error','-select_streams','a','-show_entries','stream=index','-of','csv=p=0',str(path)],capture_output=True,text=True)
    return bool(r.stdout.strip())

def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--input', required=True)
    # trim
    ap.add_argument('--start', default='')
    ap.add_argument('--end', default='')
    ap.add_argument('--duration', default='')
    # speed
    ap.add_argument('--speed', type=float, default=1.0)
    ap.add_argument('--reverse', action='store_true')
    # transform
    ap.add_argument('--width', type=int, default=0)
    ap.add_argument('--height', type=int, default=0)
    ap.add_argument('--fit', choices=['contain','cover','stretch'], default='contain')
    ap.add_argument('--rotate', choices=['0','90','180','270'], default='0')
    ap.add_argument('--flip-h', action='store_true')
    ap.add_argument('--flip-v', action='store_true')
    # adjust
    ap.add_argument('--brightness', type=float, default=0.0)
    ap.add_argument('--contrast', type=float, default=1.0)
    ap.add_argument('--saturation', type=float, default=1.0)
    ap.add_argument('--gamma', type=float, default=1.0)
    ap.add_argument('--grayscale', action='store_true')
    ap.add_argument('--vignette', action='store_true')
    ap.add_argument('--fade-in', type=float, default=0.0)
    ap.add_argument('--fade-out', type=float, default=0.0)
    # overlay
    ap.add_argument('--text', default='')
    ap.add_argument('--font-size', type=int, default=48)
    ap.add_argument('--font-color', default='white')
    ap.add_argument('--text-x', default='(w-text_w)/2')
    ap.add_argument('--text-y', default='h-th-40')
    ap.add_argument('--image', default='')
    # audio
    ap.add_argument('--audio', default='')
    ap.add_argument('--audio-mode', choices=['keep','replace','mix','mute'], default='keep')
    ap.add_argument('--volume', type=float, default=1.0)
    ap.add_argument('--audio-volume', type=float, default=1.0)
    ap.add_argument('--normalize', action='store_true')
    # export
    ap.add_argument('--crf', type=int, default=18)
    ap.add_argument('--preset', default='medium')
    ap.add_argument('--mode', default='assisted')
    ap.add_argument('--out', default='')
    args=ap.parse_args()

    inp=Path(args.input)
    if not inp.exists(): print(f'not found: {inp}', file=sys.stderr); return 2
    ff=shutil.which('ffmpeg')
    if not ff: print('ffmpeg not found', file=sys.stderr); return 2
    out_dir=Path(args.out) if args.out else Path(__file__).resolve().parent/'out'
    out_dir.mkdir(parents=True, exist_ok=True)
    out=out_dir/f"{inp.stem}_edited.mp4"

    start=parse_time(args.start)
    end=parse_time(args.end)
    dur=parse_time(args.duration)
    if end is not None and dur is not None: print('use --end or --duration, not both', file=sys.stderr); return 2
    if end is not None and start is not None: dur=max(0.0,end-start)

    with tempfile.TemporaryDirectory() as td:
        cur=inp
        step=0
        def nextp(name):
            nonlocal step; step+=1; return Path(td)/f"{step:02d}_{name}.mp4"
        # trim
        if start or dur:
            nxt=nextp('trim')
            cmd=[ff,'-y','-i',str(cur)]
            if start: cmd+=['-ss',str(start)]
            if dur: cmd+=['-t',str(dur)]
            cmd+=['-c:v','libx264','-preset','veryfast','-crf','18','-c:a','aac',str(nxt)]
            code,_,err=run(cmd)
            if code!=0: print(err[-2000:], file=sys.stderr); return 1
            cur=nxt
        # speed/reverse
        if abs(args.speed-1.0)>0.001 or args.reverse:
            nxt=nextp('speed')
            vf=[]; af=[]
            if abs(args.speed-1.0)>0.001:
                vf.append(f"setpts={1.0/args.speed}*PTS")
                # atempo chain
                f=args.speed; parts=[]
                while f>2.0: parts.append('atempo=2.0'); f/=2.0
                while f<0.5: parts.append('atempo=0.5'); f/=0.5
                parts.append(f'atempo={f:.5f}'); af.append(','.join(parts))
            if args.reverse: vf.append('reverse'); af.append('areverse')
            cmd=[ff,'-y','-i',str(cur),'-vf',','.join(vf) if vf else 'null']
            if has_audio(cur) and af: cmd+=['-af',','.join(af),'-c:a','aac']
            elif has_audio(cur): cmd+=['-c:a','aac']
            else: cmd+=['-an']
            cmd+=['-c:v','libx264','-preset','veryfast','-crf','18',str(nxt)]
            code,_,err=run(cmd)
            if code!=0: print(err[-2000:], file=sys.stderr); return 1
            cur=nxt
        # transform
        vf=[]
        if args.width>0 and args.height>0:
            w,h=args.width,args.height
            if args.fit=='stretch': vf.append(f"scale={w}:{h}")
            elif args.fit=='cover': vf.append(f"scale={w}:{h}:force_original_aspect_ratio=increase,crop={w}:{h}")
            else: vf.append(f"scale={w}:{h}:force_original_aspect_ratio=decrease,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2:black")
        elif args.width>0: vf.append(f"scale={args.width}:-2")
        elif args.height>0: vf.append(f"scale=-2:{args.height}")
        if args.rotate=='90': vf.append('transpose=1')
        elif args.rotate=='180': vf.append('transpose=1,transpose=1')
        elif args.rotate=='270': vf.append('transpose=2')
        if args.flip_h: vf.append('hflip')
        if args.flip_v: vf.append('vflip')
        # adjust
        eq=[]
        if abs(args.brightness)>0.001: eq.append(f"brightness={args.brightness}")
        if abs(args.contrast-1.0)>0.001: eq.append(f"contrast={args.contrast}")
        if abs(args.saturation-1.0)>0.001: eq.append(f"saturation={args.saturation}")
        if abs(args.gamma-1.0)>0.001: eq.append(f"gamma={args.gamma}")
        if eq: vf.append('eq='+':'.join(eq))
        if args.grayscale: vf.append('hue=s=0')
        if args.vignette: vf.append('vignette')
        d=ffprobe_dur(cur)
        if args.fade_in>0: vf.append(f"fade=t=in:st=0:d={args.fade_in}")
        if args.fade_out>0 and d>0: vf.append(f"fade=t=out:st={max(0,d-args.fade_out)}:d={args.fade_out}")
        # overlay
        overlay_input=None
        if args.image and Path(args.image).exists(): overlay_input=Path(args.image)
        if vf or overlay_input or args.text:
            nxt=nextp('fx')
            cmd=[ff,'-y','-i',str(cur)]
            if overlay_input: cmd+=['-i',str(overlay_input)]
            filters=[]; last='[0:v]'
            if vf: filters.append(f"{last}{','.join(vf)}[vfx]"); last='[vfx]'
            if overlay_input:
                filters.append(f"[1:v]format=rgba[ov]")
                filters.append(f"{last}[ov]overlay=W-w-20:H-h-20[vov]"); last='[vov]'
            if args.text:
                txt=args.text.replace('\\','\\\\').replace(':','\\:').replace("'","\\'")
                filters.append(f"{last}drawtext=text='{txt}':fontsize={args.font_size}:fontcolor={args.font_color}:x={args.text_x}:y={args.text_y}[vtx]"); last='[vtx]'
            if filters:
                filters[-1]=filters[-1].rsplit('[',1)[0]+'[vout]'
                cmd+=['-filter_complex',';'.join(filters),'-map','[vout]']
            else:
                cmd+=['-map','0:v']
            # audio handling
            if args.audio_mode=='mute' or not has_audio(cur):
                cmd+=['-an']
            elif args.audio_mode in ('replace','mix') and args.audio and Path(args.audio).exists():
                cmd+=['-i',str(args.audio)]
                aidx=2 if overlay_input else 1
                if args.audio_mode=='replace':
                    cmd+=['-map',f'{aidx}:a','-c:a','aac','-shortest']
                else:
                    cmd+=['-filter_complex',(cmd.pop(cmd.index('-filter_complex')+1)+';' if '-filter_complex' in cmd else '')+f"[0:a]volume={args.volume}[a0];[{aidx}:a]volume={args.audio_volume}[a1];[a0][a1]amix=inputs=2:duration=first[aout]",'-map','[aout]','-c:a','aac']
            else:
                af=[]
                if abs(args.volume-1.0)>0.001: af.append(f"volume={args.volume}")
                if args.fade_in>0: af.append(f"afade=t=in:st=0:d={args.fade_in}")
                if args.fade_out>0 and d>0: af.append(f"afade=t=out:st={max(0,d-args.fade_out)}:d={args.fade_out}")
                if args.normalize: af.append('loudnorm')
                if af: cmd+=['-af',','.join(af)]
                cmd+=['-map','0:a?','-c:a','aac']
            cmd+=['-c:v','libx264','-preset',args.preset,'-crf',str(args.crf),'-movflags','+faststart',str(nxt)]
            code,_,err=run(cmd)
            if code!=0: print(err[-2000:], file=sys.stderr); return 1
            cur=nxt
        # final copy to out if no steps produced a file
        if cur==inp:
            shutil.copy2(inp,out)
        else:
            shutil.copy2(cur,out)

    (out_dir/f"{inp.stem}_edited.json").write_text(json.dumps({'input':str(inp),'output':str(out)},indent=2),encoding='utf-8')
    print(f'[editor] wrote {out}')
    return 0

if __name__=='__main__': sys.exit(main())

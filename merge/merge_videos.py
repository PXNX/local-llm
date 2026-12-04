#!/usr/bin/env python3
"""Merge/concat videos in order (ffmpeg concat demuxer, optional re-encode)."""
import argparse, json, shutil, subprocess, sys, tempfile
from pathlib import Path

def run(cmd):
    r=subprocess.run(cmd,capture_output=True,text=True)
    return r.returncode, r.stdout, r.stderr

def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--input', action='append', default=[], required=True)
    ap.add_argument('--reencode', action='store_true', help='re-encode for mixed formats/codecs')
    ap.add_argument('--out', default='')
    args=ap.parse_args()
    inputs=[Path(p) for p in args.input]
    if len(inputs)<2: print('need at least 2 inputs', file=sys.stderr); return 2
    for p in inputs:
        if not p.exists(): print(f'not found: {p}', file=sys.stderr); return 2
    ff=shutil.which('ffmpeg')
    if not ff: print('ffmpeg not found', file=sys.stderr); return 2
    out_dir=Path(args.out) if args.out else Path(__file__).resolve().parent/'out'
    out_dir.mkdir(parents=True, exist_ok=True)
    out=out_dir/'merged.mp4'
    with tempfile.TemporaryDirectory() as td:
        lst=Path(td)/'list.txt'
        lst.write_text('\n'.join([f"file '{p.resolve().as_posix()}'" for p in inputs]), encoding='utf-8')
        if args.reencode:
            cmd=[ff,'-y']
            for p in inputs: cmd+=['-i',str(p)]
            n=len(inputs)
            # probe audio
            has_audio=[]
            for p in inputs:
                pr=subprocess.run([shutil.which('ffprobe') or 'ffprobe','-v','error','-select_streams','a','-show_entries','stream=index','-of','csv=p=0',str(p)],capture_output=True,text=True)
                has_audio.append(bool(pr.stdout.strip()))
            filter_parts=[]
            for i in range(n):
                filter_parts.append(f"[{i}:v]scale=1920:1080:force_original_aspect_ratio=decrease,pad=1920:1080:(ow-iw)/2:(oh-ih)/2,setsar=1,fps=30[v{i}]")
                if has_audio[i]:
                    filter_parts.append(f"[{i}:a]aformat=sample_rates=48000:channel_layouts=stereo[a{i}]")
                else:
                    filter_parts.append(f"anullsrc=r=48000:cl=stereo[a{i}]")
            concat=''.join([f"[v{i}][a{i}]" for i in range(n)])+f"concat=n={n}:v=1:a=1[v][a]"
            cmd+=['-filter_complex',';'.join(filter_parts+[concat]),'-map','[v]','-map','[a]','-c:v','libx264','-preset','medium','-crf','18','-c:a','aac','-movflags','+faststart',str(out)]
        else:
            cmd=[ff,'-y','-f','concat','-safe','0','-i',str(lst),'-c','copy','-movflags','+faststart',str(out)]
        code,_,err=run(cmd)
    if code!=0: print(err[-2000:], file=sys.stderr); return 1
    (out_dir/'merged.json').write_text(json.dumps({'inputs':[str(p) for p in inputs],'reencode':args.reencode,'output':str(out)},indent=2),encoding='utf-8')
    print(f'[merge] wrote {out}')
    return 0

if __name__=='__main__': sys.exit(main())

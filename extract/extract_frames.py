#!/usr/bin/env python3
"""Extract frames from video as images, optional contact sheet."""
import argparse, json, math, shutil, subprocess, sys
from pathlib import Path


def run(cmd):
    r=subprocess.run(cmd,capture_output=True,text=True)
    return r.returncode, r.stdout, r.stderr


def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--input', required=True)
    ap.add_argument('--mode', choices=['fps','every','scene'], default='every')
    ap.add_argument('--fps', type=float, default=1.0, help='for mode=fps')
    ap.add_argument('--every', type=float, default=2.0, help='seconds for mode=every')
    ap.add_argument('--scene-threshold', type=float, default=0.3, help='for mode=scene')
    ap.add_argument('--max-frames', type=int, default=200)
    ap.add_argument('--contact-sheet', action='store_true')
    ap.add_argument('--cols', type=int, default=4)
    ap.add_argument('--out', default='')
    args=ap.parse_args()
    inp=Path(args.input)
    if not inp.exists(): print(f'not found: {inp}', file=sys.stderr); return 2
    ff=shutil.which('ffmpeg')
    if not ff: print('ffmpeg not found', file=sys.stderr); return 2
    out_dir=Path(args.out) if args.out else Path(__file__).resolve().parent/'out'
    frames_dir=out_dir/'frames'
    frames_dir.mkdir(parents=True, exist_ok=True)

    if args.mode=='fps':
        vf=f"fps={max(0.1,args.fps)}"
    elif args.mode=='every':
        vf=f"fps=1/{max(0.1,args.every)}"
    else:
        vf=f"select='gt(scene,{args.scene_threshold})',vsync=vfr"
    out_pat=str(frames_dir/'frame_%05d.jpg')
    cmd=[ff,'-y','-i',str(inp),'-vf',vf,'-frames:v',str(max(1,args.max_frames)),out_pat]
    code,out,err=run(cmd)
    if code!=0:
        print(err[-2000:], file=sys.stderr); return 1
    frames=sorted(frames_dir.glob('frame_*.jpg'))
    result={'input':str(inp),'count':len(frames),'frames':[str(f) for f in frames]}
    if args.contact_sheet and frames:
        # simple contact sheet via ffmpeg tile
        cols=max(1,args.cols)
        rows=math.ceil(len(frames)/cols)
        # build from extracted frames
        sheet=out_dir/'contact_sheet.jpg'
        # use tile filter on input list by making a temporary concat? easier: use montage-like via ffmpeg pattern
        cmd=[ff,'-y','-i',str(frames_dir/'frame_%05d.jpg'),'-frames:v',str(len(frames)),'-vf',f"scale=480:-1,tile={cols}x{rows}:margin=8:padding=8",str(sheet)]
        code,out,err=run(cmd)
        if code==0:
            result['contact_sheet']=str(sheet)
    (out_dir/'extract.json').write_text(json.dumps(result, indent=2), encoding='utf-8')
    print(f'[extract] {len(frames)} frames -> {frames_dir}')
    return 0

if __name__=='__main__':
    sys.exit(main())

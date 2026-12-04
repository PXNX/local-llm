#!/usr/bin/env python3
"""Auto-chapter/highlight markers from silence and scene changes (ffmpeg)."""
import argparse, json, re, shutil, subprocess, sys
from pathlib import Path


def run(cmd):
    r=subprocess.run(cmd,capture_output=True,text=True)
    return r.returncode, r.stdout, r.stderr


def ffprobe_duration(path):
    ff=shutil.which('ffprobe')
    if not ff: return 0.0
    code,out,err=run([ff,'-v','error','-show_entries','format=duration','-of','default=nw=1:nk=1',str(path)])
    try: return float(out.strip())
    except Exception: return 0.0


def detect_silences(path, noise='-30dB', min_d=0.8):
    ff=shutil.which('ffmpeg')
    if not ff: return []
    code,out,err=run([ff,'-hide_banner','-i',str(path),'-af',f'silencedetect=noise={noise}:d={min_d}','-f','null','-'])
    starts=[float(m.group(1)) for m in re.finditer(r'silence_start: ([0-9.]+)', err)]
    ends=[float(m.group(1)) for m in re.finditer(r'silence_end: ([0-9.]+)', err)]
    pts=[]
    for s,e in zip(starts,ends):
        pts.append((s,e))
    return pts


def detect_scenes(path, threshold=0.30):
    ff=shutil.which('ffmpeg')
    if not ff: return []
    code,out,err=run([ff,'-hide_banner','-i',str(path),'-vf',f"select='gt(scene,{threshold})',showinfo",'-f','null','-'])
    times=[]
    for m in re.finditer(r'pts_time:([0-9.]+)', err):
        try: times.append(float(m.group(1)))
        except Exception: pass
    # dedupe close
    out=[]
    for t in times:
        if not out or t-out[-1] > 2.0: out.append(t)
    return out


def fmt_ts(s):
    s=max(0,int(s)); h=s//3600; m=(s%3600)//60; sec=s%60
    return f"{h:02d}:{m:02d}:{sec:02d}"


def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--input', required=True)
    ap.add_argument('--scene-threshold', type=float, default=0.30)
    ap.add_argument('--silence-noise', default='-30dB')
    ap.add_argument('--silence-min', type=float, default=0.8)
    ap.add_argument('--min-chapter', type=float, default=20.0, help='minimum seconds between chapters')
    ap.add_argument('--out', default='')
    args=ap.parse_args()
    inp=Path(args.input)
    if not inp.exists(): print(f'not found: {inp}', file=sys.stderr); return 2
    if not shutil.which('ffmpeg'): print('ffmpeg not found', file=sys.stderr); return 2
    dur=ffprobe_duration(inp)
    scenes=detect_scenes(inp, args.scene_threshold)
    silences=detect_silences(inp, args.silence_noise, args.silence_min)
    # chapter candidates: scene cuts, or silence midpoints
    candidates=[0.0]
    for t in scenes: candidates.append(t)
    for s,e in silences: candidates.append((s+e)/2)
    candidates=sorted(set(round(c,2) for c in candidates if 0 <= c < max(dur,0)))
    chapters=[]
    last=-10**9
    for c in candidates:
        if c-last >= args.min_chapter:
            chapters.append(c); last=c
    if not chapters or chapters[0]>1.0:
        chapters=[0.0]+chapters
    labels=[]
    for i,t in enumerate(chapters):
        labels.append({'index':i+1,'start':t,'time':fmt_ts(t),'title':f'Chapter {i+1}'})
    out_dir=Path(args.out) if args.out else Path(__file__).resolve().parent/'out'
    out_dir.mkdir(parents=True, exist_ok=True)
    base=inp.stem
    (out_dir/f'{base}.chapters.json').write_text(json.dumps({'input':str(inp),'duration':dur,'chapters':labels,'scenes':scenes,'silences':silences}, indent=2), encoding='utf-8')
    (out_dir/f'{base}.youtube_chapters.txt').write_text('\n'.join([f"{c['time']} {c['title']}" for c in labels])+'\n', encoding='utf-8')
    print(f'[chapters] {len(labels)} chapters -> {out_dir}')
    return 0



# Prefer Rust service when available
def _try_rust():
    import subprocess, sys
    root = Path(__file__).resolve().parents[2]
    for rel in [r"tools\target\release\local-llm-tools.exe", r"tools\target\debug\local-llm-tools.exe", r"tools\target\release\local-llm-tools", r"tools\target\debug\local-llm-tools"]:
        exe = root / rel
        if exe.exists():
            cmd = [str(exe), "chapters"] + sys.argv[1:]
            raise SystemExit(subprocess.call(cmd))

if __name__=='__main__':
    _try_rust()
    sys.exit(main())

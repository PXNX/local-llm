#!/usr/bin/env python3
"""Podcast/Voiceover Studio: script/text -> narrated audio, chapters, optional SRT and music bed."""
import argparse, json, re, shutil, subprocess, sys, tempfile, time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
sys.path.insert(0, str(ROOT))
sys.path.insert(0, str(ROOT / 'comedy'))

from comedy.voice import Voices, write_wav, read_wav, resample, SR  # noqa: E402
import numpy as np  # noqa: E402


def run(cmd, timeout=600):
    r = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout)
    return r.returncode, r.stdout, r.stderr


def parse_script(text):
    lines = [l.rstrip() for l in text.replace('\r\n','\n').split('\n')]
    segments = []
    speaker = 'Narrator'
    buf = []
    chapter = 'Intro'
    def flush():
        nonlocal buf
        t = ' '.join([b.strip() for b in buf]).strip()
        if t:
            segments.append({'speaker': speaker, 'text': t, 'chapter': chapter})
        buf = []
    for raw in lines:
        line = raw.strip()
        if not line:
            flush()
            continue
        m = re.match(r'^#{1,3}\s+(.*)', line)
        if m:
            flush(); chapter = m.group(1).strip() or chapter; continue
        m = re.match(r'^([A-Za-z0-9 _-]{1,32}):\s+(.*)', line)
        if m and len(m.group(1).split()) <= 3:
            flush(); speaker = m.group(1).strip(); buf.append(m.group(2).strip()); continue
        buf.append(line)
    flush()
    if not segments and text.strip():
        segments = [{'speaker':'Narrator','text':text.strip(),'chapter':'Episode'}]
    return segments


def make_cast(speakers):
    cast=[]
    for i,s in enumerate(speakers):
        cast.append({'name':s,'gender':'woman' if i%2 else 'man','role':'host'})
    return cast


def fmt_ts(seconds):
    ms = int(round(seconds*1000))
    h = ms//3600000; ms%=3600000; m=ms//60000; ms%=60000; s=ms//1000; ms%=1000
    return f"{h:02d}:{m:02d}:{s:02d},{ms:03d}"


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--input', required=True, help='script text file (.txt/.md)')
    ap.add_argument('--title', default='Podcast')
    ap.add_argument('--lang', default='English')
    ap.add_argument('--voice-engine', default='auto', choices=['auto','kokoro','sapi','hf','breeze'])
    ap.add_argument('--tts-model', default=None)
    ap.add_argument('--music', default='', help='optional background music bed')
    ap.add_argument('--music-volume', type=float, default=0.12)
    ap.add_argument('--gap-ms', type=int, default=450, help='pause between segments')
    ap.add_argument('--format', choices=['mp3','wav','m4a'], default='mp3')
    ap.add_argument('--out', default='')
    args = ap.parse_args()

    inp = Path(args.input)
    if not inp.exists():
        print(f'input not found: {inp}', file=sys.stderr)
        return 2
    text = inp.read_text(encoding='utf-8', errors='replace')
    segments = parse_script(text)
    if not segments:
        print('no segments found', file=sys.stderr)
        return 2

    speakers = []
    for s in segments:
        if s['speaker'] not in speakers: speakers.append(s['speaker'])
    cast = make_cast(speakers)
    voices = Voices(args.lang, args.voice_engine, args.tts_model)
    cast = voices.assign(cast)
    voice_by_name = {m['name']: m for m in cast}
    print(f'[podcast] {voices.label()} speakers={speakers} segments={len(segments)}')

    out_dir = Path(args.out) if args.out else HERE / 'out'
    out_dir.mkdir(parents=True, exist_ok=True)
    tmp = out_dir / '_tmp'
    tmp.mkdir(parents=True, exist_ok=True)

    sr = SR
    gap = np.zeros(int(sr * max(0, args.gap_ms)/1000.0), dtype=np.float32)
    parts = []
    timeline = []
    t = 0.0
    srt_lines = []
    for i, seg in enumerate(segments, start=1):
        member = voice_by_name.get(seg['speaker']) or cast[0]
        audio = voices.say(seg['text'], member)
        audio = np.asarray(audio, dtype=np.float32).reshape(-1)
        start = t
        parts.append(audio)
        dur = audio.shape[0]/sr
        end = start + dur
        timeline.append({'i':i,'speaker':seg['speaker'],'chapter':seg['chapter'],'start':start,'end':end,'text':seg['text']})
        srt_lines += [str(i), f"{fmt_ts(start)} --> {fmt_ts(end)}", f"{seg['speaker']}: {seg['text']}", ""]
        parts.append(gap)
        t = end + gap.shape[0]/sr
        print(f'[podcast] {i}/{len(segments)} {seg["speaker"]} {dur:.1f}s')

    full = np.concatenate(parts) if parts else np.zeros(sr, dtype=np.float32)
    voice_wav = tmp / 'voice.wav'
    write_wav(voice_wav, full, sr)

    final_wav = out_dir / f'{re.sub(r"[^A-Za-z0-9_-]+","_",args.title).strip("_") or "podcast"}.wav'
    ff = shutil.which('ffmpeg')
    if args.music and Path(args.music).exists() and ff:
        cmd = [ff,'-y','-i',str(voice_wav),'-stream_loop','-1','-i',str(args.music),
               '-filter_complex', f"[1:a]volume={max(0.0,min(2.0,args.music_volume))}[m];[m][0:a]sidechaincompress=threshold=0.03:ratio=6:attack=20:release=250[duck];[0:a][duck]amix=inputs=2:duration=first:dropout_transition=2,loudnorm=I=-16:TP=-1.5:LRA=11[out]",
               '-map','[out]','-c:a','pcm_s16le',str(final_wav)]
        code, out, err = run(cmd)
        if code != 0:
            print(err[-1500:], file=sys.stderr)
            shutil.copy2(voice_wav, final_wav)
    elif ff:
        cmd = [ff,'-y','-i',str(voice_wav),'-af','loudnorm=I=-16:TP=-1.5:LRA=11','-c:a','pcm_s16le',str(final_wav)]
        code, out, err = run(cmd)
        if code != 0:
            shutil.copy2(voice_wav, final_wav)
    else:
        shutil.copy2(voice_wav, final_wav)

    out_audio = final_wav.with_suffix('.'+args.format)
    if args.format != 'wav' and ff:
        ac = ['-c:a','libmp3lame','-b:a','192k'] if args.format=='mp3' else ['-c:a','aac','-b:a','192k']
        code, out, err = run([ff,'-y','-i',str(final_wav),*ac,str(out_audio)])
        if code != 0:
            print(err[-1500:], file=sys.stderr)
            out_audio = final_wav
    else:
        out_audio = final_wav

    srt_path = out_dir / (out_audio.stem + '.srt')
    srt_path.write_text('\n'.join(srt_lines), encoding='utf-8')
    chapters = []
    seen = set()
    for seg in timeline:
        ch = seg['chapter']
        if ch not in seen:
            seen.add(ch)
            chapters.append({'title':ch,'start':seg['start']})
    meta = {'title':args.title,'lang':args.lang,'engine':voices.label(),'speakers':speakers,'chapters':chapters,'segments':timeline,'audio':str(out_audio)}
    (out_dir / (out_audio.stem + '.chapters.json')).write_text(json.dumps(meta, indent=2, ensure_ascii=False), encoding='utf-8')
    (out_dir / (out_audio.stem + '.json')).write_text(json.dumps(meta, indent=2, ensure_ascii=False), encoding='utf-8')

    try: voices.unload()
    except Exception: pass
    print(f'[done] {out_audio}')
    print(f'[done] {srt_path}')
    return 0


if __name__ == '__main__':
    sys.exit(main())

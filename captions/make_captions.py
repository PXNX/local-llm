#!/usr/bin/env python3
"""Caption workflow: transcribe (if faster-whisper available) or use existing SRT/VTT, then burn/style captions."""
import argparse, json, shutil, subprocess, sys
from pathlib import Path


def run(cmd, timeout=3600):
    r = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout)
    return r.returncode, r.stdout, r.stderr


def have_faster_whisper():
    try:
        import faster_whisper  # noqa: F401
        return True
    except Exception:
        return False


def transcribe(inp, out_srt, model='small', lang=''):
    from faster_whisper import WhisperModel
    model_obj = WhisperModel(model, device='auto', compute_type='int8')
    segments, info = model_obj.transcribe(str(inp), language=lang or None)
    lines = []
    for i, seg in enumerate(segments, start=1):
        def ts(s):
            ms=int(round(s*1000)); h=ms//3600000; ms%=3600000; m=ms//60000; ms%=60000; sec=ms//1000; ms%=1000
            return f"{h:02d}:{m:02d}:{sec:02d},{ms:03d}"
        lines += [str(i), f"{ts(seg.start)} --> {ts(seg.end)}", seg.text.strip(), ""]
    out_srt.write_text('\n'.join(lines), encoding='utf-8')
    return {'language': getattr(info,'language',lang), 'duration': getattr(info,'duration',None)}


def to_ass(srt_path, ass_path, font='Arial', fontsize=42, color='&H00FFFFFF', outline='&H00000000'):
    # simple SRT->ASS
    txt = srt_path.read_text(encoding='utf-8', errors='replace').replace('\r\n','\n')
    blocks = [b.strip() for b in txt.split('\n\n') if b.strip()]
    header = f"""[Script Info]
ScriptType: v4.00+
PlayResX: 1920
PlayResY: 1080

[V4+ Styles]
Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding
Style: Default,{font},{fontsize},{color},&H000000FF,{outline},&H64000000,-1,0,0,0,100,100,0,0,1,2,0,2,60,60,48,1

[Events]
Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text
"""
    def srt_ts_to_ass(ts):
        # 00:00:01,234 -> 0:00:01.23
        h,m,rest = ts.split(':'); s,ms = rest.split(',')
        return f"{int(h)}:{m}:{s}.{ms[:2]}"
    events=[]
    for b in blocks:
        ls=b.split('\n')
        if len(ls)>=3 and '-->' in ls[1]:
            a,b2 = [x.strip() for x in ls[1].split('-->')]
            text='\\N'.join(ls[2:])
            events.append(f"Dialogue: 0,{srt_ts_to_ass(a)},{srt_ts_to_ass(b2)},Default,,0,0,0,,{text}")
    ass_path.write_text(header+'\n'.join(events)+'\n', encoding='utf-8')


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--input', required=True, help='video/audio input')
    ap.add_argument('--captions', default='', help='existing SRT/VTT file')
    ap.add_argument('--transcribe', action='store_true', help='transcribe with faster-whisper if installed')
    ap.add_argument('--whisper-model', default='small')
    ap.add_argument('--lang', default='')
    ap.add_argument('--burn', action='store_true', help='burn captions into video')
    ap.add_argument('--font-size', type=int, default=42)
    ap.add_argument('--out', default='')
    args = ap.parse_args()

    inp = Path(args.input)
    if not inp.exists():
        print(f'input not found: {inp}', file=sys.stderr); return 2
    out_dir = Path(args.out) if args.out else Path(__file__).resolve().parent/'out'
    out_dir.mkdir(parents=True, exist_ok=True)

    srt_path = Path(args.captions) if args.captions else out_dir/(inp.stem+'.srt')
    if args.transcribe or (not args.captions and not srt_path.exists()):
        if have_faster_whisper():
            print('[captions] transcribing with faster-whisper...')
            info = transcribe(inp, srt_path, args.whisper_model, args.lang)
            print(f"[captions] transcribed: {info}")
        elif args.transcribe:
            print('faster-whisper is not installed in the embedded Python. Provide --captions or install faster-whisper.', file=sys.stderr)
            return 2
        elif not args.captions:
            print('No captions provided and faster-whisper is not installed. Provide --captions SRT/VTT.', file=sys.stderr)
            return 2
    if not srt_path.exists():
        print(f'captions not found: {srt_path}', file=sys.stderr); return 2

    ass_path = out_dir/(inp.stem+'.ass')
    to_ass(srt_path, ass_path, fontsize=args.font_size)
    print(f'[captions] wrote {ass_path}')

    result = {'input':str(inp),'srt':str(srt_path),'ass':str(ass_path)}
    if args.burn:
        ff = shutil.which('ffmpeg')
        if not ff:
            print('ffmpeg not found', file=sys.stderr); return 2
        out_vid = out_dir/(inp.stem+'_captioned.mp4')
        ass_ff = str(ass_path.resolve()).replace('\\','/').replace(':','\\:')
        cmd = [ff,'-y','-i',str(inp),'-vf',f"ass='{ass_ff}'",'-c:v','libx264','-preset','medium','-crf','20','-c:a','copy',str(out_vid)]
        code, out, err = run(cmd)
        if code != 0:
            print(err[-2000:], file=sys.stderr); return 1
        result['burned'] = str(out_vid)
        print(f'[captions] wrote {out_vid}')
    (out_dir/(inp.stem+'.captions.json')).write_text(json.dumps(result, indent=2), encoding='utf-8')
    return 0

if __name__ == '__main__':
    sys.exit(main())

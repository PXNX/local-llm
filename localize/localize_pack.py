#!/usr/bin/env python3
"""Localization Pack: translate SRT/captions into target languages, produce localized SRT + metadata."""
import argparse, json, re, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
sys.path.insert(0, str(ROOT))


def parse_srt(text):
    blocks = re.split(r'\n\s*\n', text.replace('\r\n','\n').strip())
    out=[]
    for b in blocks:
        ls=[l for l in b.split('\n') if l.strip()!='']
        if len(ls)>=3 and '-->' in ls[1]:
            idx=ls[0].strip()
            timing=ls[1].strip()
            content='\n'.join(ls[2:]).strip()
            out.append({'i':idx,'t':timing,'text':content})
    return out


def write_srt(items, path):
    lines=[]
    for n,it in enumerate(items, start=1):
        lines += [str(n), it['t'], it['text'], '']
    path.write_text('\n'.join(lines), encoding='utf-8')


def translate_batch(texts, target_lang, source_lang='auto'):
    try:
        from common.llm import text_json
    except Exception as e:
        raise RuntimeError(f'LLM unavailable: {e}')
    prompt = (
        f"Translate the following subtitle lines to {target_lang}. "
        f"Source language: {source_lang}. "
        "Return JSON object with key 'items' containing an array of translated strings in the same order. "
        "Preserve meaning, tone, and line breaks. Do not add commentary.\n\n"
        + json.dumps({'items': texts}, ensure_ascii=False)
    )
    res = text_json(prompt, temperature=0.2)
    items = res.get('items') if isinstance(res, dict) else None
    if not isinstance(items, list) or len(items) != len(texts):
        raise RuntimeError(f'Bad translation response: {str(res)[:300]}')
    return [str(x) for x in items]


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--input', required=True, help='SRT file to translate')
    ap.add_argument('--lang', action='append', required=True, help='target language (repeatable), e.g. German, Spanish')
    ap.add_argument('--source-lang', default='auto')
    ap.add_argument('--batch-size', type=int, default=20)
    ap.add_argument('--out', default='')
    args = ap.parse_args()

    inp = Path(args.input)
    if not inp.exists():
        print(f'input not found: {inp}', file=sys.stderr); return 2
    out_dir = Path(args.out) if args.out else HERE/'out'
    out_dir.mkdir(parents=True, exist_ok=True)
    text = inp.read_text(encoding='utf-8', errors='replace')
    subs = parse_srt(text)
    if not subs:
        print('no subtitle blocks found', file=sys.stderr); return 2

    langs = [l.strip() for l in args.lang if l.strip()]
    manifest = {'input': str(inp), 'source_lang': args.source_lang, 'languages': []}
    for lang in langs:
        print(f'[localize] translating to {lang} ({len(subs)} blocks)')
        translated = []
        bs = max(1, args.batch_size)
        for i in range(0, len(subs), bs):
            batch = subs[i:i+bs]
            texts = [b['text'] for b in batch]
            try:
                out_texts = translate_batch(texts, lang, args.source_lang)
            except Exception as e:
                print(f'[localize] ERROR {lang}: {e}', file=sys.stderr)
                return 1
            for b,t in zip(batch,out_texts):
                translated.append({'i':b['i'],'t':b['t'],'text':t})
            print(f'[localize] {lang} {min(i+bs,len(subs))}/{len(subs)}')
        slug = re.sub(r'[^A-Za-z0-9_-]+','_',lang).strip('_').lower() or 'lang'
        out_srt = out_dir / f"{inp.stem}.{slug}.srt"
        write_srt(translated, out_srt)
        manifest['languages'].append({'language':lang,'slug':slug,'srt':str(out_srt),'count':len(translated)})
        print(f'[localize] wrote {out_srt}')
    (out_dir / f"{inp.stem}.localization.json").write_text(json.dumps(manifest, indent=2, ensure_ascii=False), encoding='utf-8')
    print(f"[done] {len(langs)} language(s)")
    return 0

if __name__ == '__main__':
    sys.exit(main())

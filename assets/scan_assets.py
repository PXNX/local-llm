#!/usr/bin/env python3
"""Scan asset/output folders, collect metadata/tags, detect duplicates, write manifest."""
import argparse, csv, hashlib, json, os, shutil, subprocess, sys, time
from pathlib import Path

MEDIA_EXTS = {'.mp4','.mov','.mkv','.webm','.avi','.mp3','.wav','.flac','.m4a','.aac','.ogg','.png','.jpg','.jpeg','.webp','.gif','.bmp','.svg','.pdf','.srt','.vtt','.json'}
VIDEO_EXTS = {'.mp4','.mov','.mkv','.webm','.avi'}
AUDIO_EXTS = {'.mp3','.wav','.flac','.m4a','.aac','.ogg'}
IMAGE_EXTS = {'.png','.jpg','.jpeg','.webp','.gif','.bmp','.svg'}


def run(cmd, timeout=30):
    try:
        r = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout)
        return r.returncode, r.stdout, r.stderr
    except Exception as e:
        return 1, '', str(e)


def ffprobe(path):
    ff = shutil.which('ffprobe')
    if not ff:
        return {}
    code, out, err = run([ff, '-v', 'error', '-print_format', 'json', '-show_format', '-show_streams', str(path)])
    if code != 0:
        return {}
    try:
        d = json.loads(out)
    except Exception:
        return {}
    fmt = d.get('format', {})
    streams = d.get('streams', [])
    info = {}
    if fmt.get('duration'):
        try: info['duration_s'] = round(float(fmt['duration']), 3)
        except Exception: pass
    if fmt.get('bit_rate'):
        try: info['bit_rate'] = int(fmt['bit_rate'])
        except Exception: pass
    v = next((s for s in streams if s.get('codec_type') == 'video'), None)
    a = next((s for s in streams if s.get('codec_type') == 'audio'), None)
    if v:
        info['width'] = v.get('width')
        info['height'] = v.get('height')
        info['video_codec'] = v.get('codec_name')
    if a:
        info['audio_codec'] = a.get('codec_name')
    return info


def sha256_file(path, limit_mb=512):
    size = path.stat().st_size
    if size > limit_mb * 1024 * 1024:
        return None
    h = hashlib.sha256()
    with path.open('rb') as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b''):
            h.update(chunk)
    return h.hexdigest()


def infer_tags(path: Path, meta: dict):
    tags = set()
    ext = path.suffix.lower()
    if ext in VIDEO_EXTS: tags.add('video')
    if ext in AUDIO_EXTS: tags.add('audio')
    if ext in IMAGE_EXTS: tags.add('image')
    if ext in {'.srt','.vtt'}: tags.add('captions')
    if ext == '.json': tags.add('json')
    name = path.name.lower()
    for k in ['thumb','thumbnail','poster','storyboard','contact_sheet','qa_report','mix','subtitle','caption','brand','logo','character','scene','render','out']:
        if k in name: tags.add(k)
    parts = [p.lower() for p in path.parts]
    for k in ['comedy','img2video','stickers','soundfx','topvideos','characters','caricatures','vectorize','qa','audio','thumbnail','storyboard','assets']:
        if k in parts: tags.add(k)
    d = meta.get('duration_s')
    if isinstance(d, (int,float)):
        if d < 15: tags.add('short')
        elif d > 120: tags.add('long')
    w,h = meta.get('width'), meta.get('height')
    if isinstance(w,int) and isinstance(h,int) and w and h:
        if h > w: tags.add('portrait')
        elif w > h: tags.add('landscape')
        else: tags.add('square')
    return sorted(tags)


def scan_dir(base: Path, exts, limit, do_hash, hash_limit_mb):
    items = []
    for root, dirs, files in os.walk(base):
        dirs[:] = [d for d in dirs if d not in {'.git','__pycache__','node_modules','.venv'}]
        for fn in files:
            p = Path(root) / fn
            ext = p.suffix.lower()
            if exts and ext not in exts:
                continue
            try:
                st = p.stat()
            except Exception:
                continue
            meta = {}
            if ext in VIDEO_EXTS or ext in AUDIO_EXTS or ext in IMAGE_EXTS:
                meta = ffprobe(p)
            item = {
                'path': str(p),
                'name': p.name,
                'ext': ext,
                'size': st.st_size,
                'mtime': int(st.st_mtime),
                'tags': infer_tags(p, meta),
                'meta': meta,
            }
            if do_hash:
                h = sha256_file(p, limit_mb=hash_limit_mb)
                if h: item['sha256'] = h
            items.append(item)
            if limit and len(items) >= limit:
                return items
    return items


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--scan-dir', action='append', default=[], help='directory to scan (repeatable)')
    ap.add_argument('--out', default='', help='output directory')
    ap.add_argument('--ext', action='append', default=[], help='extension filter, e.g. .mp4 (repeatable)')
    ap.add_argument('--limit', type=int, default=0, help='max files (0=all)')
    ap.add_argument('--hash', action='store_true', help='compute sha256 for duplicate detection')
    ap.add_argument('--hash-limit-mb', type=int, default=512, help='skip hashing files larger than this')
    args = ap.parse_args()

    scan_dirs = [Path(s) for s in args.scan_dir if s.strip()]
    if not scan_dirs:
        scan_dirs = [Path(__file__).resolve().parents[1]]
    exts = {e.lower() if e.startswith('.') else f'.{e.lower()}' for e in args.ext if e.strip()}
    out_dir = Path(args.out) if args.out else Path(__file__).resolve().parent / 'out'
    out_dir.mkdir(parents=True, exist_ok=True)

    all_items = []
    for d in scan_dirs:
        if not d.exists():
            print(f'[assets] missing scan dir: {d}', file=sys.stderr)
            continue
        print(f'[assets] scanning {d}')
        all_items.extend(scan_dir(d, exts, args.limit - len(all_items) if args.limit else 0, args.hash, args.hash_limit_mb))
        if args.limit and len(all_items) >= args.limit:
            break

    # duplicates by sha256 or by size+name fallback
    dup_groups = []
    by_hash = {}
    for it in all_items:
        h = it.get('sha256')
        if h: by_hash.setdefault(h, []).append(it['path'])
    for h, paths in by_hash.items():
        if len(paths) > 1:
            dup_groups.append({'type':'sha256','key':h,'paths':paths})
    if not args.hash:
        by_size = {}
        for it in all_items:
            by_size.setdefault(it['size'], []).append(it['path'])
        for sz, paths in by_size.items():
            if len(paths) > 1:
                dup_groups.append({'type':'size','key':str(sz),'paths':paths})

    manifest = {
        'created_at': time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime()),
        'scan_dirs': [str(d) for d in scan_dirs],
        'count': len(all_items),
        'total_bytes': sum(i['size'] for i in all_items),
        'duplicates': dup_groups,
        'items': all_items,
    }
    json_path = out_dir / 'assets_manifest.json'
    csv_path = out_dir / 'assets_manifest.csv'
    md_path = out_dir / 'assets_manifest.md'
    json_path.write_text(json.dumps(manifest, indent=2, ensure_ascii=False), encoding='utf-8')
    with csv_path.open('w', newline='', encoding='utf-8') as f:
        w = csv.writer(f)
        w.writerow(['path','name','ext','size','mtime','tags','duration_s','width','height'])
        for it in all_items:
            m = it.get('meta',{})
            w.writerow([it['path'],it['name'],it['ext'],it['size'],it['mtime'],';'.join(it.get('tags',[])),m.get('duration_s',''),m.get('width',''),m.get('height','')])
    lines = ['# Asset Library Manifest','',f"Created: {manifest['created_at']}",f"Files: {manifest['count']}",f"Total size: {manifest['total_bytes']} bytes",f"Duplicate groups: {len(dup_groups)}",'']
    for g in dup_groups[:50]:
        lines.append(f"- **{g['type']}** `{g['key']}`: {len(g['paths'])} files")
    md_path.write_text('\n'.join(lines)+'\n', encoding='utf-8')
    print(f'[assets] files={len(all_items)} duplicates={len(dup_groups)}')
    print(f'[assets] wrote {json_path}')
    print(f'[assets] wrote {csv_path}')
    print(f'[assets] wrote {md_path}')
    return 0




# Prefer Rust service when available
def _try_rust():
    import subprocess, sys
    root = Path(__file__).resolve().parents[1]
    for rel in [r"tools\target\release\local-llm-tools.exe", r"tools\target\debug\local-llm-tools.exe", r"tools\target\release\local-llm-tools", r"tools\target\debug\local-llm-tools"]:
        exe = root / rel
        if exe.exists():
            cmd = [str(exe), "asset-scan"] + sys.argv[1:]
            raise SystemExit(subprocess.call(cmd))

if __name__ == '__main__':
    _try_rust()
    sys.exit(main())

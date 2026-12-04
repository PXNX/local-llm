#!/usr/bin/env python3
"""Generate a browsable HTML gallery for media/assets in a folder."""
import argparse, html, json, os, shutil, subprocess, sys
from pathlib import Path

IMG={'.png','.jpg','.jpeg','.webp','.gif','.bmp'}
VID={'.mp4','.mov','.mkv','.webm','.avi'}
AUD={'.mp3','.wav','.flac','.m4a','.aac','.ogg'}


def run(cmd):
    try:
        r=subprocess.run(cmd,capture_output=True,text=True,timeout=120)
        return r.returncode==0
    except Exception:
        return False


def thumb_for(src: Path, thumbs: Path):
    ext=src.suffix.lower()
    out = thumbs/(src.stem + '.jpg')
    if out.exists(): return out.name
    ff=shutil.which('ffmpeg')
    if ext in IMG:
        if ff and run([ff,'-y','-i',str(src),'-vf','scale=480:-1',str(out)]): return out.name
        try:
            from PIL import Image
            im=Image.open(src).convert('RGB'); im.thumbnail((480,480))
            out.parent.mkdir(parents=True, exist_ok=True); im.save(out,'JPEG',quality=85); return out.name
        except Exception:
            return None
    if ext in VID and ff:
        if run([ff,'-y','-ss','00:00:01','-i',str(src),'-frames:v','1','-vf','scale=480:-1',str(out)]): return out.name
    return None


def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--scan-dir', required=True)
    ap.add_argument('--out', default='')
    ap.add_argument('--title', default='Asset Gallery')
    ap.add_argument('--limit', type=int, default=500)
    args=ap.parse_args()
    scan=Path(args.scan_dir)
    if not scan.exists():
        print(f'not found: {scan}', file=sys.stderr); return 2
    out_dir=Path(args.out) if args.out else Path(__file__).resolve().parent/'out'
    thumbs=out_dir/'thumbs'
    out_dir.mkdir(parents=True, exist_ok=True); thumbs.mkdir(parents=True, exist_ok=True)

    items=[]
    for root,dirs,files in os.walk(scan):
        dirs[:] = [d for d in dirs if d not in {'.git','__pycache__','node_modules'}]
        for fn in sorted(files):
            p=Path(root)/fn
            ext=p.suffix.lower()
            if ext not in IMG|VID|AUD: continue
            thumb=thumb_for(p, thumbs)
            items.append({'path':str(p),'name':p.name,'ext':ext,'thumb':f'thumbs/{thumb}' if thumb else None,'kind':'video' if ext in VID else 'audio' if ext in AUD else 'image'})
            if args.limit and len(items)>=args.limit: break
        if args.limit and len(items)>=args.limit: break

    data=json.dumps(items)
    title=html.escape(args.title)
    scan_esc=html.escape(str(scan))
    html_doc = """<!doctype html><html><head><meta charset='utf-8'><meta name='viewport' content='width=device-width,initial-scale=1'>
<title>__TITLE__</title>
<style>
:root{--bg:#0b1020;--card:#141b2d;--txt:#e7eefc;--muted:#93a4bf;--accent:#6ee7ff}
body{margin:0;font-family:system-ui,Segoe UI,Arial;background:linear-gradient(180deg,#0b1020,#111827);color:var(--txt)}
header{padding:24px 28px;border-bottom:1px solid #22314d;position:sticky;top:0;background:#0b1020cc;backdrop-filter:blur(8px)}
h1{margin:0;font-size:28px} p{color:var(--muted)}
.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(240px,1fr));gap:16px;padding:24px}
.card{background:var(--card);border:1px solid #24324f;border-radius:14px;overflow:hidden;box-shadow:0 10px 30px #0004;transition:transform .18s ease, box-shadow .18s ease}
.card:hover{transform:translateY(-4px);box-shadow:0 18px 40px #0006}
.thumb{aspect-ratio:16/10;background:#0f172a;display:flex;align-items:center;justify-content:center;overflow:hidden}
.thumb img{width:100%;height:100%;object-fit:cover}
.meta{padding:12px} .name{font-size:14px;word-break:break-word} .kind{font-size:12px;color:var(--accent);text-transform:uppercase;margin-bottom:4px}
a{color:inherit;text-decoration:none}
.badge{display:inline-block;padding:2px 8px;border-radius:999px;background:#1f2a44;color:var(--muted);font-size:12px;margin-left:8px}
</style></head><body>
<header><h1>__TITLE__ <span class='badge'>__COUNT__ items</span></h1><p>__SCAN__</p></header>
<div class='grid' id='grid'></div>
<script>const items=__DATA__;const g=document.getElementById('grid');
for(const it of items){const a=document.createElement('a');a.href=it.path;a.target='_blank';a.className='card';
a.innerHTML=`<div class='thumb'>${it.thumb?`<img src='${it.thumb}' loading='lazy'>`:`<div style='color:#93a4bf;font-size:13px'>${it.ext}</div>`}</div><div class='meta'><div class='kind'>${it.kind}</div><div class='name'>${it.name}</div></div>`;
g.appendChild(a);}
</script></body></html>"""
    html_doc = html_doc.replace('__TITLE__', title).replace('__COUNT__', str(len(items))).replace('__SCAN__', scan_esc).replace('__DATA__', data)
    out=out_dir/'gallery.html'
    out.write_text(html_doc, encoding='utf-8')
    (out_dir/'gallery.json').write_text(json.dumps({'title':args.title,'scan_dir':str(scan),'count':len(items),'items':items}, indent=2), encoding='utf-8')
    print(f'[gallery] wrote {out}')
    return 0



# Prefer Rust service when available
def _try_rust():
    import subprocess, sys
    root = Path(__file__).resolve().parents[2]
    for rel in [r"tools\target\release\local-llm-tools.exe", r"tools\target\debug\local-llm-tools.exe", r"tools\target\release\local-llm-tools", r"tools\target\debug\local-llm-tools"]:
        exe = root / rel
        if exe.exists():
            cmd = [str(exe), "gallery"] + sys.argv[1:]
            raise SystemExit(subprocess.call(cmd))

if __name__=='__main__':
    _try_rust()
    sys.exit(main())

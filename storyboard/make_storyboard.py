#!/usr/bin/env python3
"""Create a storyboard/shotlist JSON and contact sheet from a script or topic."""
import argparse, json, math, sys, textwrap
from pathlib import Path

def load_text(path_or_text):
    p=Path(path_or_text)
    if p.exists(): return p.read_text(encoding='utf-8', errors='replace')
    return path_or_text

def split_scenes(text):
    # simple split by blank lines or "Scene" headings
    lines=[l.rstrip() for l in text.replace('\r\n','\n').split('\n')]
    scenes=[]; cur=[]
    for l in lines:
        if not l.strip():
            if cur: scenes.append('\n'.join(cur).strip()); cur=[]
            continue
        if l.lower().startswith('scene ') and cur:
            scenes.append('\n'.join(cur).strip()); cur=[l.strip()]
        else:
            cur.append(l.strip())
    if cur: scenes.append('\n'.join(cur).strip())
    if not scenes and text.strip(): scenes=[text.strip()]
    return scenes

def make_storyboard(text, title):
    scenes=split_scenes(text)
    out={"title": title or "Storyboard", "scenes": []}
    for i,s in enumerate(scenes, start=1):
        lines=s.splitlines()
        heading=lines[0] if lines else f"Scene {i}"
        body='\n'.join(lines[1:]).strip() if len(lines)>1 else ('' if heading.lower().startswith('scene') else heading)
        if not heading.lower().startswith('scene'): heading=f"Scene {i}: {heading[:60]}"
        out["scenes"].append({
            "id": i,
            "heading": heading,
            "description": body or s[:200],
            "shot": "medium",
            "camera": "static",
            "duration_s": 4,
            "notes": "",
            "prompt": (body or s)[:300],
        })
    return out

def contact_sheet(story, out_path):
    try:
        from PIL import Image, ImageDraw, ImageFont
    except Exception:
        return None
    scenes=story.get("scenes",[])
    cols=3
    rows=max(1, math.ceil(len(scenes)/cols))
    W,H=1280,720
    pad=20
    cell_w=(W-pad*(cols+1))//cols
    cell_h=(H-pad*(rows+1))//rows
    im=Image.new('RGB',(W,H),(20,24,32))
    draw=ImageDraw.Draw(im)
    try: font=ImageFont.truetype('arial.ttf',16)
    except Exception: font=ImageFont.load_default()
    try: small=ImageFont.truetype('arial.ttf',13)
    except Exception: small=ImageFont.load_default()
    draw.text((pad,8), story.get('title','Storyboard'), fill=(240,240,240), font=font)
    for idx,sc in enumerate(scenes):
        r,c=divmod(idx,cols)
        x=pad+c*(cell_w+pad)
        y=40+pad+r*(cell_h+pad)
        draw.rectangle([x,y,x+cell_w,y+cell_h], outline=(90,100,120), width=2, fill=(35,40,52))
        head=sc.get('heading','')[:40]
        draw.text((x+8,y+8), head, fill=(120,220,255), font=font)
        desc=textwrap.fill(sc.get('description',''), width=38)[:220]
        draw.multiline_text((x+8,y+36), desc, fill=(220,220,220), font=small, spacing=2)
        meta=f"{sc.get('shot','')} | {sc.get('camera','')} | {sc.get('duration_s',4)}s"
        draw.text((x+8,y+cell_h-22), meta, fill=(180,180,180), font=small)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    im.save(out_path)
    return out_path

def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--input', required=True, help='script file or text')
    ap.add_argument('--title', default='')
    ap.add_argument('--out', default='')
    args=ap.parse_args()
    text=load_text(args.input)
    story=make_storyboard(text, args.title)
    out_dir=Path(args.out) if args.out else Path(__file__).resolve().parent/'out'
    out_dir.mkdir(parents=True, exist_ok=True)
    json_path=out_dir/'storyboard.json'
    json_path.write_text(json.dumps(story, indent=2, ensure_ascii=False), encoding='utf-8')
    sheet=contact_sheet(story, out_dir/'contact_sheet.png')
    print(f'[storyboard] {json_path}')
    if sheet: print(f'[storyboard] {sheet}')
    return 0

if __name__=='__main__':
    sys.exit(main())

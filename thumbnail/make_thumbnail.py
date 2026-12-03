#!/usr/bin/env python3
"""Generate thumbnail/poster variants with brand kit and text layout."""
import argparse, json, sys
from pathlib import Path

PRESETS = {
    "youtube": (1280, 720),
    "shorts": (1080, 1920),
    "square": (1080, 1080),
    "twitter": (1600, 900),
}

def hex_rgb(h, default=(20,20,20)):
    try:
        h=h.lstrip('#')
        if len(h)==6: return tuple(int(h[i:i+2],16) for i in (0,2,4))
    except Exception: pass
    return default

def load_brand(path):
    if not path: return {}
    p=Path(path)
    if not p.exists(): return {}
    try: return json.loads(p.read_text(encoding='utf-8'))
    except Exception: return {}

def fit_font(draw, text, font_path, max_w, max_h, start=96, min_size=24):
    from PIL import ImageFont
    size=start
    while size>=min_size:
        try:
            font=ImageFont.truetype(font_path, size) if font_path and Path(font_path).exists() else ImageFont.truetype("arial.ttf", size)
        except Exception:
            font=ImageFont.load_default()
            return font
        bb=draw.textbbox((0,0), text, font=font)
        w,h=bb[2]-bb[0], bb[3]-bb[1]
        if w<=max_w and h<=max_h: return font
        size-=4
    try: return ImageFont.truetype("arial.ttf", min_size)
    except Exception: return ImageFont.load_default()

def make_one(title, subtitle, out_path, size, bg_path, brand):
    from PIL import Image, ImageDraw, ImageFont, ImageFilter
    W,H=size
    colors=(brand.get("colors") or {})
    bg=hex_rgb(colors.get("background","#111827"))
    primary=hex_rgb(colors.get("primary","#6C5CE7"))
    textc=hex_rgb(colors.get("text","#F8FAFC"))
    accent=hex_rgb(colors.get("accent","#22D3EE"))
    if bg_path and Path(bg_path).exists():
        im=Image.open(bg_path).convert("RGB").resize((W,H), Image.LANCZOS)
        im=im.filter(ImageFilter.GaussianBlur(radius=0))
        overlay=Image.new("RGBA",(W,H),(0,0,0,110))
        im=Image.alpha_composite(im.convert("RGBA"), overlay).convert("RGB")
    else:
        im=Image.new("RGB",(W,H),bg)
        # simple gradient
        for y in range(H):
            t=y/max(1,H-1)
            r=int(bg[0]*(1-t)+primary[0]*t*0.35)
            g=int(bg[1]*(1-t)+primary[1]*t*0.35)
            b=int(bg[2]*(1-t)+primary[2]*t*0.35)
            ImageDraw.Draw(im).line([(0,y),(W,y)], fill=(r,g,b))
    draw=ImageDraw.Draw(im)
    margin=int(W*0.06)
    # accent bar
    draw.rectangle([0, H-int(H*0.03), W, H], fill=accent)
    # title
    title_font=fit_font(draw, title, None, W-margin*2, int(H*0.35), start=int(H*0.12))
    sub_font=fit_font(draw, subtitle or " ", None, W-margin*2, int(H*0.12), start=int(H*0.055))
    y=int(H*0.28)
    if title:
        bb=draw.textbbox((0,0), title, font=title_font)
        tw,th=bb[2]-bb[0], bb[3]-bb[1]
        draw.rectangle([margin-10,y-10,margin+tw+10,y+th+10], fill=(0,0,0,120))
        draw.text((margin,y), title, font=title_font, fill=textc)
        y += th + int(H*0.04)
    if subtitle:
        bb=draw.textbbox((0,0), subtitle, font=sub_font)
        tw,th=bb[2]-bb[0], bb[3]-bb[1]
        draw.text((margin,y), subtitle, font=sub_font, fill=accent)
    # logo
    logo = brand.get("logo") or brand.get("watermark")
    if logo and Path(logo).exists():
        try:
            lg=Image.open(logo).convert("RGBA")
            lw=int(W*0.12)
            lg.thumbnail((lw,lw), Image.LANCZOS)
            im.paste(lg,(W-lw-margin, margin), lg)
        except Exception: pass
    handle = brand.get("handle") or brand.get("name") or ""
    if handle:
        try: hf=ImageFont.truetype("arial.ttf", int(H*0.035))
        except Exception: hf=ImageFont.load_default()
        bb=draw.textbbox((0,0), handle, font=hf)
        tw,th=bb[2]-bb[0], bb[3]-bb[1]
        draw.rectangle([margin-8,H-margin-th-8,margin+tw+8,H-margin+8], fill=(0,0,0,120))
        draw.text((margin,H-margin-th), handle, font=hf, fill=textc)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    im.save(out_path)
    return out_path

def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--title", required=True)
    ap.add_argument("--subtitle", default="")
    ap.add_argument("--background", default="", help="optional background image")
    ap.add_argument("--brand-kit", default="", help="optional brand_kit.json")
    ap.add_argument("--preset", action="append", choices=list(PRESETS.keys()), help="output preset (repeatable)")
    ap.add_argument("--width", type=int, default=0)
    ap.add_argument("--height", type=int, default=0)
    ap.add_argument("--out", default="")
    args=ap.parse_args()
    brand=load_brand(args.brand_kit)
    presets=args.preset or ["youtube"]
    sizes=[]
    for p in presets: sizes.append((p, PRESETS[p]))
    if args.width and args.height: sizes.append(("custom", (args.width,args.height)))
    out_dir=Path(args.out) if args.out else Path(__file__).resolve().parent/"out"
    out_dir.mkdir(parents=True, exist_ok=True)
    made=[]
    for name,(w,h) in sizes:
        out=out_dir/f"thumbnail_{name}_{w}x{h}.png"
        make_one(args.title, args.subtitle, out, (w,h), args.background, brand)
        print(f"[thumb] {out}")
        made.append(str(out))
    (out_dir/"thumbnails.json").write_text(json.dumps({"title":args.title,"subtitle":args.subtitle,"outputs":made}, indent=2), encoding='utf-8')
    return 0

if __name__ == "__main__":
    sys.exit(main())

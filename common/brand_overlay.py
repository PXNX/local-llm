import json, shutil, subprocess
from pathlib import Path

def load_brand_kit(path):
    if not path: return {}
    p = Path(path)
    if not p.exists(): return {}
    try:
        return json.loads(p.read_text(encoding="utf-8"))
    except Exception:
        return {}

def apply_brand_to_video(video_path, brand_kit_path, out_path=None):
    kit = load_brand_kit(brand_kit_path)
    if not kit: return Path(video_path)
    src = Path(video_path)
    out = Path(out_path) if out_path else src.with_name(src.stem + "_branded" + src.suffix)
    ff = shutil.which("ffmpeg")
    if not ff or not src.exists(): return src
    logo = kit.get("logo") or kit.get("watermark")
    handle = kit.get("handle") or kit.get("name") or ""
    if not ((logo and Path(logo).exists()) or handle):
        return src
    cmd = [ff, "-y", "-i", str(src)]
    filter_parts = []
    last = "[0:v]"
    if logo and Path(logo).exists():
        cmd += ["-i", str(logo)]
        filter_parts.append("[1:v]scale=iw*0.12:-1[lg]")
        filter_parts.append(f"{last}[lg]overlay=W-w-20:H-h-20[v1]")
        last = "[v1]"
    if handle:
        txt = str(handle).replace("\\", "\\\\").replace(":", "\\:").replace("'", "\\'").replace("%", "\\%")
        filter_parts.append(f"{last}drawtext=text='{txt}':x=w-tw-20:y=20:fontsize=max(18\\,h/40):fontcolor=white@0.9:box=1:boxcolor=black@0.35:boxborderw=8[vout]")
        last = "[vout]"
    else:
        # rename last to vout
        if last != "[0:v]":
            filter_parts[-1] = filter_parts[-1].rsplit("[",1)[0] + "[vout]"
            last = "[vout]"
        else:
            return src
    if src.suffix.lower() == ".webm":
        cmd += ["-filter_complex", ";".join(filter_parts), "-map", last, "-map", "0:a?", "-c:v", "libvpx-vp9", "-crf", "30", "-b:v", "0", "-c:a", "libopus", str(out)]
    else:
        cmd += ["-filter_complex", ";".join(filter_parts), "-map", last, "-map", "0:a?", "-c:v", "libx264", "-crf", "18", "-preset", "veryfast", "-c:a", "copy", str(out)]
    try:
        r = subprocess.run(cmd, capture_output=True, text=True)
        if r.returncode == 0 and out.exists() and out.stat().st_size > 0:
            if out_path is None:
                try:
                    shutil.move(str(out), str(src))
                    return src
                except Exception:
                    return out
            return out
    except Exception:
        pass
    return src

def apply_brand_to_image(image_path, brand_kit_path, out_path=None):
    kit = load_brand_kit(brand_kit_path)
    if not kit: return Path(image_path)
    src = Path(image_path)
    out = Path(out_path) if out_path else src
    try:
        from PIL import Image, ImageDraw, ImageFont
    except Exception:
        return src
    try:
        im = Image.open(src).convert("RGBA")
        logo = kit.get("logo") or kit.get("watermark")
        handle = kit.get("handle") or kit.get("name") or ""
        if logo and Path(logo).exists():
            lg = Image.open(logo).convert("RGBA")
            tw = max(32, im.width // 8)
            lg.thumbnail((tw, tw), Image.LANCZOS)
            im.alpha_composite(lg, (im.width - lg.width - 12, im.height - lg.height - 12))
        if handle:
            draw = ImageDraw.Draw(im)
            try: font = ImageFont.truetype("arial.ttf", max(14, im.width // 40))
            except Exception: font = ImageFont.load_default()
            txt = str(handle)
            bb = draw.textbbox((0,0), txt, font=font)
            tw, th = bb[2]-bb[0], bb[3]-bb[1]
            x, y = im.width - tw - 14, 12
            draw.rectangle([x-6,y-4,x+tw+6,y+th+4], fill=(0,0,0,90))
            draw.text((x,y), txt, font=font, fill=(255,255,255,230))
        if out.suffix.lower() in {".jpg",".jpeg"}:
            im.convert("RGB").save(out)
        else:
            im.save(out)
        return out
    except Exception:
        return src

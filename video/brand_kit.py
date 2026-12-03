import argparse, json
from pathlib import Path

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--name", default="")
    ap.add_argument("--handle", default="")
    ap.add_argument("--website", default="")
    ap.add_argument("--tagline", default="")
    ap.add_argument("--primary-color", default="#6C5CE7")
    ap.add_argument("--secondary-color", default="#111827")
    ap.add_argument("--accent-color", default="#22D3EE")
    ap.add_argument("--background-color", default="#0B1020")
    ap.add_argument("--text-color", default="#F8FAFC")
    ap.add_argument("--font-title", default="Fredoka")
    ap.add_argument("--font-body", default="Inter")
    ap.add_argument("--logo", default="")
    ap.add_argument("--watermark", default="")
    ap.add_argument("--outro-text", default="")
    ap.add_argument("--cta", default="")
    ap.add_argument("--subtitles", action="store_true")
    ap.add_argument("--lower-thirds", action="store_true")
    ap.add_argument("--watermark-enabled", action="store_true")
    ap.add_argument("--out", default="")
    args = ap.parse_args()
    out = Path(args.out) if args.out else Path(__file__).resolve().parent / "out" / "brandkit"
    out.mkdir(parents=True, exist_ok=True)
    kit = {
        "version": 1,
        "name": args.name,
        "handle": args.handle,
        "website": args.website,
        "tagline": args.tagline,
        "colors": {
            "primary": args.primary_color,
            "secondary": args.secondary_color,
            "accent": args.accent_color,
            "background": args.background_color,
            "text": args.text_color,
        },
        "fonts": {"title": args.font_title, "body": args.font_body},
        "logo": args.logo,
        "watermark": args.watermark,
        "outro_text": args.outro_text,
        "cta": args.cta,
        "defaults": {
            "subtitles": bool(args.subtitles),
            "lower_thirds": bool(args.lower_thirds),
            "watermark_enabled": bool(args.watermark_enabled),
        },
    }
    path = out / "brand_kit.json"
    path.write_text(json.dumps(kit, indent=2, ensure_ascii=False), encoding="utf-8")
    print(f"[brandkit] wrote {path}")

if __name__ == "__main__":
    main()

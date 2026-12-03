"""Detect face/mouth rig for a character image and output JSON.

Usage:
  python comedy/face_rig.py path/to/image.png
  python comedy/face_rig.py path/to/image.png --write character.json
"""
import argparse
import json
from pathlib import Path

from PIL import Image

import face


def detect(path: Path) -> dict:
    img = Image.open(path)
    info = face.find(img)
    rig = {
        "found": bool(info.get("found")),
        "face": [round(float(x), 5) for x in info.get("face", (0, 0, 1, 1))],
        "mouth": [round(float(x), 5) for x in info.get("mouth", (0.5, 0.8, 0.2))],
    }
    if info.get("mouth_box"):
        rig["mouth_box"] = [round(float(x), 5) for x in info["mouth_box"]]
    if info.get("skin"):
        rig["skin"] = [int(x) for x in info["skin"]]
    return rig


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("image", type=Path)
    ap.add_argument("--write", type=Path, help="Merge rig into this character JSON file")
    args = ap.parse_args()
    rig = detect(args.image)
    if args.write:
        data = {}
        if args.write.exists():
            try:
                data = json.loads(args.write.read_text(encoding="utf-8"))
            except Exception:
                data = {}
        data["rig"] = rig
        args.write.write_text(json.dumps(data, indent=2, ensure_ascii=False), encoding="utf-8")
    print(json.dumps(rig, ensure_ascii=False))


if __name__ == "__main__":
    main()

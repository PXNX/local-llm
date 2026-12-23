# Social Export Pack

**GUI:** Studio > Publish > *Social Export Pack* · **Rust:** `src/services/media/src/social.rs` ·
**Python:** `workflows/social/export_social.py` · **CLI:** `local-llm-tools social` ·
**Models:** none

Export one video into several social formats in one run, with optional burned captions, a
title, and brand-kit overlays (handle, logo/watermark).

## Inputs / outputs

- Input: one video, optional captions (`.srt`/`.ass`/`.vtt`), optional `brand_kit.json`.
- Output folder: default `social/out`.
- Outputs: `<stem>_<preset>_<width>x<height>.mp4` per preset, `social_exports.json`, plus
  `social_title.txt` / `social_handle.txt` when a title/handle is set.

## Presets

`vertical` 1080x1920, `square` 1080x1080, `landscape` 1920x1080, `portrait` 1080x1350.
Vertical, square and landscape are used when none is chosen.

## Important options

| Option | Default | Meaning |
|---|---|---|
| `--input` | required | video file |
| `--preset` | repeatable | preset names |
| `--mode` | `crop` | `crop` to fill the frame or `pad` to fit it |
| `--captions` | empty | subtitles to burn in |
| `--title` | empty | title overlay |
| `--brand-kit` | empty | brand kit JSON |
| `--out` | empty | output folder |

## Example

```bat
local-llm-tools social --input promo.mp4 --preset vertical --preset square --mode crop --brand-kit brand_kit.json --out social/out
```

The GUI form exposes the same fields and runs the native tool when it is built, the Python
script otherwise.

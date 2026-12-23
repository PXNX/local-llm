# Video Producer / Brand Kit

**GUI:** Studio > Publish > *Video Producer*, Studio > Tools > *Brand Kit / CI* ·
**Python:** `workflows/video/produce.py`, `workflows/video/brand_kit.py` ·
**Models:** none

## Brand Kit / CI

Defines a brand identity once and writes it to `brand_kit.json`: name, handle, website,
tagline, colors (primary, secondary, accent, background, text), title/body fonts, logo,
watermark, outro text, CTA and defaults (subtitles, lower thirds, watermark). Other flows accept
the file as an optional `--brand-kit` argument.

```bat
ComfyUI_windows_portable\python_embeded\python.exe -s workflows\video\brand_kit.py --name "My Channel" --handle @me --primary-color "#6C5CE7" --out video/out/brandkit
```

Output: `video/out/brandkit/brand_kit.json` (or the chosen folder).

## Video Producer

Template-driven branded videos: promo, explainer, talking-head, repurposer, testimonial,
internal-update and localization. It composes a background (video, image or color), text
overlays (title, hook, wrapped script, CTA, handle), optional logo, music, voiceover, subtitles
and watermark, with an aspect ratio and duration.

| Option | Default | Meaning |
|---|---|---|
| `--template` | `promo` | one of the seven templates |
| `--title`, `--hook`, `--script-text`, `--cta` | empty | text content |
| `--brand-kit` | empty | `brand_kit.json` for CI defaults |
| `--media` | repeatable | background video/image |
| `--logo`, `--music`, `--voiceover` | empty | optional assets |
| `--aspect` | `16:9` | output shape |
| `--duration` | `30` | seconds |
| `--subtitles`, `--watermark` | off | enable them |
| `--out` | empty | output folder (default `video/out/producer`) |

The GUI forms expose the same fields and run the Python scripts.

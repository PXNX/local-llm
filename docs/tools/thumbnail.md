# Thumbnail / Poster

**GUI:** Studio > Publish > *Thumbnail / Poster* · **Python:** `workflows/thumbnail/make_thumbnail.py` ·
**Models:** none

Generate branded thumbnail/poster variants from a title, an optional subtitle, an optional
background image and an optional `brand_kit.json`. Presets cover YouTube, Shorts, square and
Twitter; a custom width x height overrides them.

## Inputs / outputs

- Inputs: title (required), subtitle, background image, brand kit.
- Output folder: default `thumbnail/out`.
- Output: one image per chosen preset (or the custom size).

## Important options

| Option | Default | Meaning |
|---|---|---|
| `--title` | required | main text |
| `--subtitle` | empty | second line |
| `--background` | empty | background image |
| `--brand-kit` | empty | `brand_kit.json` (colors, fonts, logo) |
| `--preset` | `youtube` | repeatable: `youtube`, `shorts`, `square`, `twitter` |
| `--width`, `--height` | `0` | custom size, `0` = ignore |
| `--out` | empty | output folder |

## Example

```bat
ComfyUI_windows_portable\python_embeded\python.exe -s workflows\thumbnail\make_thumbnail.py --title "Big news" --preset youtube --preset shorts --brand-kit video/out/brandkit/brand_kit.json
```

The GUI form exposes the same fields and runs the Python script.

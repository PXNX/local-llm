# Slideshow Maker

**GUI:** Studio > Edit Video > *Slideshow Maker* · **Rust:** `src/services/media/src/slideshow.rs` ·
**Python:** `workflows/slideshow/make_slideshow.py` · **CLI:** `local-llm-tools slideshow` ·
**Models:** none

Turn images (or whole folders of images) into a video slideshow, optionally with a music track,
a fixed seconds-per-image timing, resolution and fit mode. Folders are scanned for images and
sorted.

## Inputs / outputs

- Inputs: image files or folders, repeatable (drag & drop accepts several).
- Optional audio file.
- Output folder: default `slideshow/out`.
- Outputs: `slideshow.mp4` and `slideshow.json`.

## Important options

| Option | Default | Meaning |
|---|---|---|
| `--input` | required, repeatable | image file or folder |
| `--audio` | empty | music/audio for the slideshow |
| `--duration` | `3.0` | seconds per image |
| `--fps` | `30` | output frame rate |
| `--width`, `--height` | `1920`, `1080` | output size |
| `--fit` | `contain` | `contain` (letterbox) or `cover` (fill and crop) |
| `--out` | empty | output folder |

## Example

```bat
local-llm-tools slideshow --input photos/ --audio track.mp3 --duration 2.5 --out slideshow/out
```

The GUI form exposes the same fields and runs the native tool when it is built, the Python
script otherwise.

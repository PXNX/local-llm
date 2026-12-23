# Text / Overlay

**GUI:** Studio > Edit Video > *Edit: Text/Overlay* · **Rust:** `src/services/media/src/overlay.rs` ·
**Python:** `workflows/overlay/overlay_video.py` · **CLI:** `local-llm-tools overlay` ·
**Models:** none

Draw text, a logo/image overlay or a watermark onto a video. Text and image are independent:
position each with ffmpeg expressions, scale and fade the image, optionally put a box behind the
text.

## Inputs / outputs

- Input: one video file, optional image/logo.
- Output folder: default `overlay/out`.
- Outputs: `<input stem>_overlay.<ext>` plus a JSON sidecar (and the text file when a text was
  drawn).

## Important options

| Option | Default | Meaning |
|---|---|---|
| `--input` | required | video file |
| `--text` | empty | text to draw |
| `--text-x`, `--text-y` | `(w-text_w)/2`, `h-th-40` | ffmpeg position expressions |
| `--font-size`, `--font-color` | `48`, `white` | text style |
| `--box`, `--box-color` | off, `black@0.5` | background box behind the text |
| `--font` | empty | font file (native tool only; a common system font when empty) |
| `--image` | empty | image/logo to overlay |
| `--image-x`, `--image-y` | `W-w-20`, `H-h-20` | image position |
| `--image-scale`, `--image-opacity` | `1.0`, `1.0` | image size factor and opacity |
| `--out` | empty | output folder |

## Example

```bat
local-llm-tools overlay --input in.mp4 --text "Hello" --font-size 64 --image logo.png --image-scale 0.3 --out overlay/out
```

The GUI form exposes the same fields and runs the native tool when it is built, the Python
script otherwise.

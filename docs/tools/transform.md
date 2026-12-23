# Transform

**GUI:** Studio > Edit Video > *Edit: Transform* · **Rust:** `src/services/media/src/transform.rs` ·
**Python:** `workflows/transform/transform_video.py` · **CLI:** `local-llm-tools transform` ·
**Models:** none

Resize, crop, rotate, flip and pad a video with ffmpeg. Width or height `0` keeps the aspect
ratio. Fit decides what happens when the target box and the source shape differ: `contain`
letterboxes (pads), `cover` fills the box (crops), `stretch` distorts.

## Inputs / outputs

- Input: one video file.
- Output folder: default `transform/out`.
- Output: `<input stem>_transform.<ext>` plus a JSON sidecar.

## Important options

| Option | Default | Meaning |
|---|---|---|
| `--input` | required | video file |
| `--width`, `--height` | `0` | target size; `0` keeps the aspect |
| `--fit` | `contain` | `contain`, `cover` or `stretch` |
| `--rotate` | `0` | `0`, `90`, `180`, `270` |
| `--flip-h`, `--flip-v` | off | mirror horizontally / vertically |
| `--crop` | empty | crop first, `w:h:x:y` |
| `--pad-color` | `black` | color of the padding |
| `--out` | empty | output folder |

## Example

```bat
local-llm-tools transform --input in.mp4 --width 1080 --height 1920 --fit cover --out transform/out
```

The GUI form exposes the same fields and runs the native tool when it is built, the Python
script otherwise.

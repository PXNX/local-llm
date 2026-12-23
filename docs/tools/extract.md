# Frame Extractor

**GUI:** Studio > Edit Video > *Frame Extractor* · **Rust:** `src/services/media/src/extract.rs` ·
**Python:** `workflows/extract/extract_frames.py` · **CLI:** `local-llm-tools extract` ·
**Models:** none

Pull frames out of a video and optionally build a contact sheet. Three sampling modes: every N
seconds, a fixed FPS, or scene changes (ffmpeg's scene score).

## Inputs / outputs

- Input: one video file.
- Output folder: default `extract/out`.
- Outputs: `frames/frame_%05d.jpg`, optional `contact_sheet.jpg`, and `extract.json`.

## Important options

| Option | Default | Meaning |
|---|---|---|
| `--input` | required | video file |
| `--mode` | `every` | `every`, `fps` or `scene` |
| `--fps` | `1.0` | frames per second for `fps` mode |
| `--every` | `2.0` | seconds between frames for `every` mode |
| `--scene-threshold` | `0.3` | scene score for `scene` mode |
| `--max-frames` | `200` | stop after this many frames |
| `--contact-sheet` | off | also build a contact sheet |
| `--cols` | `4` | contact-sheet columns |
| `--out` | empty | output folder |

## Example

```bat
local-llm-tools extract --input in.mp4 --mode scene --contact-sheet --cols 5 --out extract/out
```

The GUI form exposes the same fields and runs the native tool when it is built, the Python
script otherwise.

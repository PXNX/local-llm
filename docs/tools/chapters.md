# Auto-Chapters / Highlights

**GUI:** Studio > Publish > *Auto-Chapters / Highlights* · **Rust:** `src/services/media/src/chapters.rs` ·
**Python:** `workflows/chapters/make_chapters.py` · **CLI:** `local-llm-tools chapters` ·
**Models:** none

Find chapter boundaries from ffmpeg scene changes and silences, then write a chapter list, a
JSON sidecar and ready-to-paste YouTube chapter text. A minimum chapter length keeps the list
usable.

## Inputs / outputs

- Input: one video/audio file.
- Output folder: default `chapters/out`.
- Outputs: `<base>.chapters.json` and `<base>.youtube_chapters.txt`.

## Important options

| Option | Default | Meaning |
|---|---|---|
| `--input` | required | media file |
| `--scene-threshold` | `0.30` | `0..1`, lower = more sensitive |
| `--silence-noise` | `-30dB` | ffmpeg silencedetect noise level |
| `--silence-min` | `0.8` | minimum silence length in seconds |
| `--min-chapter` | `20.0` | minimum seconds between chapters |
| `--out` | empty | output folder |

## Example

```bat
local-llm-tools chapters --input talk.mp4 --min-chapter 30 --out chapters/out
```

The GUI form exposes the same fields and runs the native tool when it is built, the Python
script otherwise.

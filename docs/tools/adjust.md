# Color / Filters

**GUI:** Studio > Edit Video > *Edit: Color/Filters* · **Rust:** `src/services/media/src/adjust.rs` ·
**Python:** `workflows/adjust/adjust_video.py` · **CLI:** `local-llm-tools adjust` ·
**Models:** none

Adjust a video's look: brightness, contrast, saturation, gamma, fade in/out, vignette and
grayscale, all in one ffmpeg filter chain.

## Inputs / outputs

- Input: one video file.
- Output folder: default `adjust/out`.
- Outputs: `<input stem>_adjust.<ext>` and `<input stem>_adjust.json`.

## Important options

| Option | Default | Meaning |
|---|---|---|
| `--input` | required | video file |
| `--brightness` | `0.0` | `-1..1` |
| `--contrast` | `1.0` | `0..3` |
| `--saturation` | `1.0` | `0..3` |
| `--gamma` | `1.0` | `0.1..10` |
| `--vignette`, `--grayscale` | off | effects |
| `--fade-in`, `--fade-out` | `0.0` | seconds |
| `--duration` | `0.0` | needed for fade-out; probed from the input when `0` |
| `--out` | empty | output folder |

## Example

```bat
local-llm-tools adjust --input in.mp4 --brightness 0.1 --contrast 1.2 --vignette --fade-in 1 --out adjust/out
```

The GUI page (sliders plus effects, fades and output folder) runs the native tool when it is
built, the Python script otherwise.

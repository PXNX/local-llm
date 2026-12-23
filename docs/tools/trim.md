# Trim / Cut

**GUI:** Studio > Edit Video > *Edit: Trim/Cut* · **Rust:** `src/services/media/src/trim.rs` ·
**Python:** `workflows/trim/trim_video.py` · **CLI:** `local-llm-tools trim` · **Models:** none

Cut a section out of a video by start/end or by duration. *Accurate* mode re-encodes
(frame-precise); *fast* mode stream-copies, which is much quicker but can only cut on keyframes.

## Inputs / outputs

- Input: one video file (drag & drop works).
- Output folder: the form's folder, default `trim/out`.
- Output: `<input stem>_trim.<input extension>`.

## Important options

| Option | Default | Meaning |
|---|---|---|
| `--input` | required | video to cut |
| `--start` | `0` | start time, seconds (`12.5`) or `HH:MM:SS` (`01:02:03`, `2:03`) |
| `--end` | empty | end time; mutually exclusive with `--duration` |
| `--duration` | empty | length of the cut instead of an end time |
| `--mode` | `accurate` | `accurate` re-encodes (H.264/AAC), `fast` copies streams |
| `--out` | empty | output folder |

The GUI page has the same fields (input, start, end, duration, mode, output folder).

## Example

```bat
local-llm-tools trim --input clip.mp4 --start 00:00:05 --duration 10 --mode accurate --out trim/out
```

The GUI runs this native command when `local-llm-tools` is built and falls back to the Python
script otherwise. The Python script accepts the same arguments.

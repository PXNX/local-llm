# Speed / Reverse

**GUI:** Studio > Edit Video > *Edit: Speed/Reverse* · **Rust:** `src/services/media/src/speed.rs` ·
**Python:** `workflows/speed/speed_video.py` · **CLI:** `local-llm-tools speed` ·
**Models:** none

Change playback speed, reverse the clip, or build a boomerang (forward + reverse) clip. Audio is
sped up with a chained `atempo` filter (ffmpeg only accepts 0.5-2.0 per instance), and can be
muted.

## Inputs / outputs

- Input: one video file.
- Output folder: default `speed/out`.
- Output: `<input stem>_speed.<ext>` plus a JSON sidecar.

## Important options

| Option | Default | Meaning |
|---|---|---|
| `--input` | required | video file |
| `--speed` | `1.0` | factor, `0.1`-`8.0` in the GUI (`1.0` = normal) |
| `--reverse` | off | play backwards |
| `--boomerang` | off | forward then reverse |
| `--mute` | off | drop the audio |
| `--out` | empty | output folder |

## Example

```bat
local-llm-tools speed --input in.mp4 --speed 2 --boomerang --out speed/out
```

The GUI form (speed, reverse, boomerang, mute, output folder) runs the native tool when it is
built, the Python script otherwise.

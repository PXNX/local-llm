# Edit: Audio

**GUI:** Studio > Edit Video > *Edit: Audio* · **Python:** `workflows/audioedit/audio_edit.py` ·
**Models:** none

Change a video's audio track: replace it with another file, mix the two, mute it, or extract the
audio. Volume, fades and loudness normalization apply to the track. ffmpeg only; the video
stream is copied.

## Inputs / outputs

- Input: one video file; an audio file for `replace`/`mix`.
- Output folder: default `audioedit/out`.
- Outputs:
  - `extract` -> `<stem>.m4a` (AAC)
  - other modes -> `<stem>_audio.<input extension>`
  - plus `<stem>_audio.json` with input, mode and output.

## Important options

| Option | Default | Meaning |
|---|---|---|
| `--input` | required | video file |
| `--mode` | `replace` | `replace`, `mix`, `mute` or `extract` |
| `--audio` | empty | audio file for replace/mix |
| `--volume` | `1.0` | original audio volume |
| `--audio-volume` | `1.0` | volume of the new audio |
| `--fade-in`, `--fade-out` | `0.0` | seconds |
| `--duration` | `0.0` | probed from the input when `0` |
| `--normalize` | off | loudness normalize |
| `--out` | empty | output folder |

## Example

```bat
ComfyUI_windows_portable\python_embeded\python.exe -s workflows\audioedit\audio_edit.py --input in.mp4 --mode mix --audio music.mp3 --audio-volume 0.4 --normalize
```

The GUI form exposes the same fields and runs this Python script.

# Auto-Subtitle / Caption

**GUI:** Studio > Publish > *Auto-Subtitle / Caption* · **Python:** `workflows/captions/make_captions.py` ·
**Models:** optional faster-whisper model (downloaded on use) · **LLM:** no

Use an existing SRT/VTT/ASS file or transcribe the media with faster-whisper (when it is
installed), generate a styled ASS subtitle, and optionally burn the captions into the video.

## Inputs / outputs

- Input: a video/audio file, and/or a captions file.
- Output folder: default `captions/out`.
- Output: the styled ASS subtitle and, with burn-in, a captioned video.

## Important options

| Option | Default | Meaning |
|---|---|---|
| `--input` | required | video/audio input |
| `--captions` | empty | existing SRT/VTT |
| `--transcribe` | off | transcribe with faster-whisper if installed |
| `--whisper-model` | `small` | faster-whisper model name |
| `--lang` | empty | language code |
| `--burn` | off | render captions into the video |
| `--font-size` | `42` | ASS style font size |
| `--out` | empty | output folder |

## Example

```bat
ComfyUI_windows_portable\python_embeded\python.exe -s workflows\captions\make_captions.py --input talk.mp4 --transcribe --burn --font-size 48
```

The GUI form has the same fields (input, captions file, transcribe, whisper model, language,
burn-in, font size, output folder).

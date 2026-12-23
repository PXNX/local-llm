# Podcast / Voiceover

**GUI:** Studio > Publish > *Podcast / Voiceover* · **Python:** `workflows/podcast/make_podcast.py` ·
**Models:** TTS engines use the models folder (`kokoro/`, Hugging Face cache, ...)

Turn a written script into narrated audio with chapter markers, an SRT, an optional music bed
and loudness normalization. The script can mark speakers (`Speaker: line`) and chapters
(`# heading`).

## Inputs / outputs

- Input: a `.txt`/`.md` script.
- Output folder: default `podcast/out`.
- Outputs: narrated audio (`mp3`, `wav` or `m4a`), chapter markers and SRT.

## Important options

| Option | Default | Meaning |
|---|---|---|
| `--input` | required | script file |
| `--title` | `Podcast` | episode title |
| `--lang` | `English` | TTS language |
| `--voice-engine` | `auto` | `auto`, `kokoro`, `sapi`, `hf`, `breeze` |
| `--tts-model` | empty | model id for the `hf` engine |
| `--music` | empty | background music |
| `--music-volume` | `0.12` | music level before ducking |
| `--gap-ms` | `450` | pause between segments |
| `--format` | `mp3` | `mp3`, `wav` or `m4a` |
| `--out` | empty | output folder |

## Example

```bat
ComfyUI_windows_portable\python_embeded\python.exe -s workflows\podcast\make_podcast.py --input episode.md --title "Episode 1" --voice-engine kokoro --music intro.mp3
```

The GUI form exposes the same fields and runs the Python script.

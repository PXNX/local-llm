# Audio Mix / Ducking

**GUI:** Studio > Tools > *Audio Mix / Ducking* · **Rust:** `src/services/media/src/audio.rs` ·
**Python:** `workflows/audio/mix_audio.py` · **CLI:** `local-llm-tools audio-mix` ·
**Models:** none

Mix a voiceover with a music bed and extra SFX layers. The music is looped to the voiceover's
length and ducked under the speech with a sidechain compressor; fades and an optional EBU R128
loudness normalization finish the mix. All ffmpeg.

## Inputs / outputs

- Inputs: voiceover (required), music bed, any number of SFX layers.
- Output: `mix.<format>` in the chosen folder (or exactly the given file path), default
  `audio/out`.

## Important options

| Option | Default | Meaning |
|---|---|---|
| `--voice` | required | main speech track |
| `--music` | empty | background music (looped) |
| `--sfx` | repeatable | extra audio layers |
| `--format` | `mp3` | `mp3`, `wav` or `m4a` |
| `--music-volume` | `0.20` | music level before ducking |
| `--duck` | `8.0` | sidechain ratio for the ducking |
| `--fade-in`, `--fade-out` | `0.5`, `1.0` | seconds |
| `--loudnorm` | off | normalize loudness on the final mix |
| `--out` | empty | output file or folder |

## Example

```bat
local-llm-tools audio-mix --voice vo.wav --music bed.mp3 --sfx whoosh.wav --duck 8 --loudnorm --out audio/out
```

The GUI form exposes the same fields and runs the native tool when it is built, the Python
script otherwise.

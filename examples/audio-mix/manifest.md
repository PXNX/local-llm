# audio-mix examples

Command shape: `local-llm-tools.exe audio-mix --voice <wav> [options] --out <file>` (always an explicit output file; a `.json` sidecar is written next to it).

| # | file | options used | what it shows |
|---|------|--------------|---------------|
| 01 | 01_voice-only.wav | `--format wav` | Voice alone, uncompressed wav |
| 02 | 02_voice-only-default-fades.mp3 | (defaults) | Voice only with the default 0.5 s fade-in / 1 s fade-out, mp3 |
| 03 | 03_voice-music-vol0.2-duck8.mp3 | `--music music.wav --music-volume 0.2 --duck 8` | Standard music bed ducked under the voice |
| 04 | 04_voice-music-vol0.05-duck20.mp3 | `--music music.wav --music-volume 0.05 --duck 20` | Very quiet music with heavy ducking |
| 05 | 05_voice-music-vol0.6-duck2.wav | `--music music.wav --music-volume 0.6 --duck 2 --format wav` | Loud music with light ducking, wav |
| 06 | 06_voice-music-sfx.m4a | `--music music.wav --sfx sfx.wav --format m4a` | Voice + music + one SFX layer, m4a |
| 07 | 07_voice-music-2sfx.mp3 | `--music music.wav --sfx sfx.wav --sfx sfx.wav` | Two repeated SFX layers on top of the bed |
| 08 | 08_voice-fades-2s.wav | `--fade-in 2 --fade-out 2 --format wav` | Long 2 s fades on the voice |
| 09 | 09_voice-music-loudnorm.mp3 | `--music music.wav --loudnorm` | EBU R128 loudness-normalized mix |
| 10 | 10_full-mix-loudnorm.m4a | `--music music.wav --music-volume 0.3 --duck 12 --sfx sfx.wav --fade-in 1 --fade-out 1.5 --loudnorm --format m4a` | Everything combined: ducked bed, SFX, fades and loudnorm, m4a |

All outputs probed with ffprobe: 6 s, audio stream present, > 1 KB.

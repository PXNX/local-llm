# speed examples

`--out` is an output **directory**: the tool writes `<input stem>_speed.mp4` (plus a `.json` sidecar) inside it. Each example was run into a staging dir and renamed to `NN.mp4`.

| # | file | options used | what it shows |
|---|---|---|---|
| 01 | 01.mp4 | `--input base-short.mp4 --speed 0.5` | slow motion 0.5x, 4 s -> 7.97 s (source silent) |
| 02 | 02.mp4 | `--input base-landscape.mp4 --speed 2` | 2x speed-up, 12 s -> 6.07 s |
| 03 | 03.mp4 | `--input base-landscape.mp4 --speed 4` | 4x speed-up, 12 s -> 3.07 s |
| 04 | 04.mp4 | `--input parts/sq1.mp4 --speed 0.25` | extreme slow motion 0.25x of a 1 s clip -> 3.94 s |
| 05 | 05.mp4 | `--input base-short.mp4 --reverse` | reversed 4 s clip (silent, no audio to reverse) |
| 06 | 06.mp4 | `--input base-portrait.mp4 --reverse` | reversed portrait clip with audio, 8 s |
| 07 | 07.mp4 | `--input parts/s2.mp4 --boomerang` | boomerang (forward + backward), 2 s -> 4 s |
| 08 | 08.mp4 | `--input parts/sq1.mp4 --boomerang --mute` | boomerang with audio stripped, 1 s -> 2 s |
| 09 | 09.mp4 | `--input base-landscape.mp4 --speed 2 --mute` | 2x speed with the audio track removed |
| 10 | 10.mp4 | `--input base-short.mp4 --speed 1.5` | mild 1.5x speed-up, 4 s -> 2.70 s |

All outputs verified with `media-qa`: video present, durations 2.00-8.00 s.

Note: `--boomerang` on a source without an audio stream fails (the filtergraph reverses `[0:a]` unconditionally: "matches no streams"). Example 07 therefore uses a 2 s clip that has audio.

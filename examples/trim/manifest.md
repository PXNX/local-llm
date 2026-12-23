# trim examples

`--out` is an output **directory**: the tool writes `<input stem>_trim.mp4` (plus a `.json` sidecar) inside it. Each example was run into a staging dir and renamed to `NN.mp4`.

| # | file | options used | what it shows |
|---|---|---|---|
| 01 | 01.mp4 | `--input base-landscape.mp4 --start 0 --end 3` | exact 3 s cut from the start, accurate (re-encode) mode |
| 02 | 02.mp4 | `--input base-landscape.mp4 --start 2 --duration 4` | `--duration` instead of `--end`: 4 s starting at 2 s |
| 03 | 03.mp4 | `--input base-landscape.mp4 --start 1 --end 5 --mode fast` | stream-copy cut; keyframe snapping makes it 4.10 s instead of 4 s |
| 04 | 04.mp4 | `--input base-portrait.mp4 --start 0 --end 4` | accurate cut of the first half of the 8 s portrait clip |
| 05 | 05.mp4 | `--input base-portrait.mp4 --start 2 --end 6 --mode fast` | fast cut from the middle of the portrait clip (4.17 s) |
| 06 | 06.mp4 | `--input base-scenes.mp4 --start 5 --end 10` | accurate cut spanning scenes 2-3 of the 20 s scenes clip |
| 07 | 07.mp4 | `--input base-scenes.mp4 --start 12 --duration 5` | 5 s from 12 s, deep into the scenes clip |
| 08 | 08.mp4 | `--input base-scenes.mp4 --start 3 --end 7 --mode fast` | fast cut across a scene change (4.19 s) |
| 09 | 09.mp4 | `--input base-short.mp4 --start 0 --end 2` | shortest example (2 s); source is silent so output has no audio |
| 10 | 10.mp4 | `--input base-square.mp4 --start 1 --end 4` | 3 s from the middle of the square clip |

All outputs verified with `media-qa`: video stream present, durations 2.00-4.19 s, resolutions match their sources.

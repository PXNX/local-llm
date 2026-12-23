# transform examples

`--out` is an output **directory**: the tool writes `<input stem>_transform.mp4` (plus a `.json` sidecar) inside it. Each example was run into a staging dir and renamed to `NN.mp4`.

Inputs are 4-8 s clips (short 640x360, square 720x720, portrait 720x1280) so every output stays short.

| # | file | options used | what it shows |
|---|---|---|---|
| 01 | 01.mp4 | `--input base-square.mp4 --width 640` | width-only resize keeps the aspect ratio: 720x720 -> 640x640 |
| 02 | 02.mp4 | `--input base-square.mp4 --width 1280 --height 720 --fit contain --pad-color red` | square letterboxed into 16:9 with red bars (corner pixel verified RGB 253,0,0) |
| 03 | 03.mp4 | `--input base-portrait.mp4 --width 640 --height 360 --fit cover` | portrait cropped to fill 16:9, 720x1280 -> 640x360 |
| 04 | 04.mp4 | `--input base-square.mp4 --crop 320:320:100:100` | square crop of 320x320 at offset (100,100) |
| 05 | 05.mp4 | `--input base-short.mp4 --crop 200:100:50:50` | non-square crop, 200x100 at (50,50) |
| 06 | 06.mp4 | `--input base-short.mp4 --rotate 90` | 90° rotation: 640x360 -> 360x640 |
| 07 | 07.mp4 | `--input base-square.mp4 --rotate 180` | upside-down, dimensions unchanged |
| 08 | 08.mp4 | `--input base-portrait.mp4 --rotate 270` | 270° rotation: 720x1280 -> 1280x720 |
| 09 | 09.mp4 | `--input base-square.mp4 --flip-h` | horizontal mirror |
| 10 | 10.mp4 | `--input base-short.mp4 --flip-v` | vertical mirror |

All outputs verified with `media-qa`: video present, durations 4.00-8.00 s, resolutions as listed above.

# merge examples

`--out` is an output **directory**: the tool writes `merged.mp4` (plus a `.json` sidecar) inside it. Each example was run into a staging dir and renamed to `NN.mp4`.

Clips are 2 s trims of the sources, kept in `parts/` (`l2a`-`l2d` landscape, `p2a`/`p2b` portrait, `s2`/`q2` square, `sh2` silent short). Merge takes repeated `--input` flags.

| # | file | options used | what it shows |
|---|---|---|---|
| 01 | 01.mp4 | `--input l2a --input l2b` | 2-clip same-format concat, no re-encode (4.02 s, 1280x720) |
| 02 | 02.mp4 | `--input l2a --input l2b --input l2c` | 3-clip concat (6.02 s) |
| 03 | 03.mp4 | `--input l2a --input l2b --input l2c --input l2d` | 4-clip concat (8.02 s) |
| 04 | 04.mp4 | `--input p2a --input p2b` | portrait concat (4.02 s, 720x1280) |
| 05 | 05.mp4 | `--input s2 --input q2` | square concat (4.02 s, 720x720) |
| 06 | 06.mp4 | `--input l2a --input l2b --crossfade 0.5` | 0.5 s crossfade between 2 clips (3.50 s, re-encoded to 1920x1080) |
| 07 | 07.mp4 | `--input l2a --input l2b --crossfade 1.0` | 1.0 s crossfade (3.00 s) |
| 08 | 08.mp4 | `--input l2a --input l2b --input l2c --crossfade 0.5` | 0.5 s crossfade across 3 clips (5.00 s) |
| 09 | 09.mp4 | `--input l2a --input p2a --input s2 --reencode` | mixed resolutions (landscape + portrait + square) unified to 1920x1080 (6.00 s) |
| 10 | 10.mp4 | `--input l2a --input sh2 --reencode` | mixed resolution and a silent input (640x360 short) filled with audio (4.00 s) |

All outputs verified with `media-qa`: video present, durations 3.00-8.02 s. Re-encoded outputs are 1920x1080; plain concats keep the source resolution.

# extract examples

All outputs in this folder were produced with `local-llm-tools.exe extract`. `--out` is a folder: frames land in `<out>\frames\` (and `<out>\contact_sheet.jpg` with `--contact-sheet`), next to an `extract.json`.

| # | run folder | options used | what it shows |
|---|---|---|---|
| 01 | 01-fps2 | `--input base-landscape.mp4 --mode fps --fps 2` | 2 frames per second from the 12 s landscape clip (24 frames) |
| 02 | 02-fps5-max10 | `--input base-short.mp4 --mode fps --fps 5 --max-frames 10` | high frame rate capped by `--max-frames` (10 frames instead of 20) |
| 03 | 03-fps1-scenes | `--input base-scenes.mp4 --mode fps --fps 1` | one frame per second across the 20 s multi-scene clip (20 frames) |
| 04 | 04-every1 | `--input base-square.mp4 --mode every --every 1` | one frame every second from the 6 s square clip (6 frames) |
| 05 | 05-every3-scenes | `--input base-scenes.mp4 --mode every --every 3` | sparse sampling every 3 s from the scenes clip (7 frames) |
| 06 | 06-every2-max5 | `--input base-landscape.mp4 --mode every --every 2 --max-frames 5` | every 2 s but stopped after 5 frames |
| 07 | 07-sheet-cols2 | `--input base-scenes.mp4 --mode fps --fps 1 --contact-sheet --cols 2` | contact sheet with 2 columns plus 20 individual frames |
| 08 | 08-sheet-cols8 | `--input base-landscape.mp4 --mode fps --fps 1 --contact-sheet --cols 8` | wide 8-column contact sheet of the landscape clip |
| 09 | 09-fps025-scenes | `--input base-scenes.mp4 --mode fps --fps 0.25` | one frame every 4 s (5 frames) |
| 10 | 10-sheet-cols4-square | `--input base-square.mp4 --mode every 2 --contact-sheet --cols 4` | 4-column contact sheet from every-2s sampling (3 frames) |

Verification: all 115 JPGs are valid images (ffprobe) and every file is > 1 KB; the three contact sheets are 41.7 KB, 106 KB and 18.6 KB.

Failed: `--mode scene` (tested with `--scene-threshold 0.2` and `0.5` on base-scenes.mp4) fails in this build: ffmpeg rejects the filter chain `select='gt(scene,0.2)',vsync=vfr` with `No option name near 'vfr'`. Replaced by extra fps/every/contact-sheet variants above.

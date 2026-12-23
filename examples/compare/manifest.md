# compare examples

All outputs in this folder were produced with `local-llm-tools.exe compare`. `--out` is a folder containing `compare_<mode>.mp4`. Output length is the longer of the two inputs (no trim option), so the short source clips (4 s, 6 s, 8 s) are used to keep results short.

| # | file | options used | what it shows |
|---|---|---|---|
| 01 | 01-vstack-short-square\compare_vstack.mp4 | `--a base-short --b base-square --mode vstack --audio b` | vertical stack, audio taken from input B (6 s, 1280x2000) |
| 02 | 02-vstack-portrait-square\compare_vstack.mp4 | `--a base-portrait --b base-square --mode vstack --audio a` | vertical stack, audio from input A (8 s, 1280x3556) |
| 03 | 03-vstack-square-portrait\compare_vstack.mp4 | `--a base-square --b base-portrait --mode vstack --audio none` | vertical stack without audio (8 s) |
| 04 | 04-vstack-labels-short-portrait\compare_vstack.mp4 | `--a base-short --b base-portrait --mode vstack --audio b --label-a "Silent 4s" --label-b "Portrait 8s"` | custom labels on each panel, audio from B (8 s) |
| 05 | 05-vstack-labels-portrait-short\compare_vstack.mp4 | `--a base-portrait --b base-short --mode vstack --audio none --label-a "Portrait" --label-b "Short"` | reversed order, labels, silent (8 s) |
| 06 | 06-vstack-square-short-audio-a\compare_vstack.mp4 | `--a base-square --b base-short --mode vstack --audio a --label-a "Square" --label-b "Short"` | audio from A while B is the silent clip (6 s) |
| 07 | 07-vstack-audio-b-labels\compare_vstack.mp4 | `--a base-portrait --b base-square --mode vstack --audio b --label-a "Portrait A" --label-b "Square B"` | labels + audio from B (8 s) |
| 08 | 08-vstack-square-portrait-audio-a\compare_vstack.mp4 | `--a base-square --b base-portrait --mode vstack --audio a --label-a "Square A" --label-b "Portrait B"` | labels + audio from A (8 s) |
| 09 | 09-hstack-short-landscape\compare_hstack.mp4 | `--a base-short --b base-landscape --mode hstack --audio none --label-a "Short 4s" --label-b "Landscape 12s"` | horizontal side-by-side (1920x540); 12 s because the longer input defines the length |
| 10 | 10-vstack-square-short-noaudio\compare_vstack.mp4 | `--a base-square --b base-short --mode vstack --audio none --label-a "Square 6s" --label-b "Short 4s"` | silent stack, labels describe the sources (6 s) |

Verification: all 10 MP4s pass `media-qa` (video stream present, expected resolution; "no audio stream" warnings only where `--audio none` or the silent source was chosen).

Notes:
- `hstack` only works when both inputs have the same aspect ratio (it scales each to the same width and requires equal heights); pairing base-short with base-square failed with `Input 1 height 960 does not match input 0 height 540`. `vstack` accepts mixed aspect ratios.
- No hstack pair of the real sources is shorter than 12 s, hence 09 is the one output above the 2-8 s target.

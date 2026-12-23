# adjust examples

Command shape: `local-llm-tools.exe adjust --input <video> [options] --out <folder>` (outputs land as `<input>_adjust.mp4` plus a `.json` sidecar, renamed here to `01..10`).

| # | file | options used | what it shows |
|---|------|--------------|---------------|
| 01 | 01_brightness-plus-0.3.mp4 | `--brightness 0.3` | Brighter image |
| 02 | 02_brightness-minus-0.4-contrast-1.3.mp4 | `--brightness=-0.4 --contrast 1.3` | Darker but punchier (negative values need the `=` form in PowerShell) |
| 03 | 03_contrast-2-saturation-1.6.mp4 | `--contrast 2 --saturation 1.6` | High contrast with vivid colors |
| 04 | 04_saturation-2.mp4 | `--saturation 2` | Oversaturated look on a multi-scene clip |
| 05 | 05_gamma-2.2.mp4 | `--gamma 2.2` | Lifted midtones |
| 06 | 06_vignette-landscape.mp4 | `--vignette` | Darkened edges (landscape) |
| 07 | 07_grayscale-portrait.mp4 | `--grayscale` | Black and white (portrait) |
| 08 | 08_fade-in-1s.mp4 | `--fade-in 1` | Fades in from black over 1 s |
| 09 | 09_fade-out-1.5s.mp4 | `--fade-out 1.5 --duration 6` | Fades to black at the end (duration passed explicitly) |
| 10 | 10_combo-all-options.mp4 | `--brightness 0.1 --contrast 1.2 --saturation 1.3 --gamma 1.1 --vignette --fade-in 0.5 --fade-out 1 --duration 8` | Everything combined: color tweak, vignette and both fades |

All outputs probed with ffprobe: 4-8 s, video stream present, > 1 KB.

# overlay examples

Command shape: `local-llm-tools.exe overlay --input <video> [options] --out <folder>` (outputs land as `<input>_overlay.mp4` plus a `.json`/`_text.txt` sidecar, renamed here to `01..10`).

| # | file | options used | what it shows |
|---|------|--------------|---------------|
| 01 | 01_text-default-square.mp4 | `--text "SUBQ DEMO" --font-size 48 --font-color white` | Plain white caption at the default bottom-center position on a square clip |
| 02 | 02_text-top-left-red-portrait.mp4 | `--text "TOP LEFT" --text-x 20 --text-y 20 --font-size 64 --font-color red` | Large red text pinned to the top-left corner (portrait) |
| 03 | 03_text-boxed-square.mp4 | `--text "BOXED" --text-x 40 --text-y 40 --font-size 56 --font-color black --box --box-color "white@0.8"` | Black text on a translucent white box near the top-left |
| 04 | 04_text-centered-yellow-box.mp4 | `--text "CENTER" --text-x "(w-text_w)/2" --text-y "(h-text_h)/2" --font-size 36 --font-color yellow --box --box-color "black@0.4"` | Centered yellow caption over a dark box |
| 05 | 05_text-watermark-bottom-right.mp4 | `--text "WATERMARK" --text-x "w-text_w-20" --text-y "h-text_h-20" --font-size 28 --font-color white --box --box-color "blue@0.5"` | Small watermark bottom-right with a blue box |
| 06 | 06_logo-top-left.mp4 | `--image logo.png --image-x 10 --image-y 10 --image-scale 1` | Logo at native size in the top-left corner |
| 07 | 07_logo-bottom-right-half-opacity.mp4 | `--image logo.png --image-x "W-w-10" --image-y "H-h-10" --image-scale 2 --image-opacity 0.5` | 2x logo at 50% opacity, bottom-right |
| 08 | 08_logo-center-scaled-3x.mp4 | `--image logo.png --image-x "(W-w)/2" --image-y "(H-h)/2" --image-scale 3 --image-opacity 0.8` | 3x centered logo at 80% opacity |
| 09 | 09_text-plus-logo-landscape.mp4 | `--text "COMBINED" --text-x 20 --text-y 20 --font-size 40 --font-color orange --image logo.png --image-x "W-w-20" --image-y "H-h-20" --image-scale 1.5 --image-opacity 0.9` | Text top-left plus logo bottom-right in one pass |
| 10 | 10_text-bottom-centered-red-box.mp4 | `--text "SCENE TITLE" --text-x "(w-text_w)/2" --text-y "h-text_h-20" --font-size 32 --font-color white --box --box-color "red@0.6"` | Bottom-centered title with a red box on a multi-scene clip |

All outputs probed with ffprobe: 4-8 s, video stream present, > 1 KB.

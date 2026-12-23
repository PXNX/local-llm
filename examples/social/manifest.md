# social examples

All outputs were produced with `local-llm-tools.exe social` (`--out` is a folder; one MP4 per preset, named `<input>_<preset>_<WxH>.mp4`, plus `social_exports.json`). Inputs are the short source clips (4-8 s) so every export stays short. Preset sizes: vertical/pad 1080x1920, square 1080x1080, portrait 1080x1350 (4:5), landscape 1920x1080.

| # | file | options used | what it shows |
|---|---|---|---|
| 01 | 01-vertical-crop\base-short_vertical_1080x1920.mp4 | `--input base-short.mp4 --preset vertical --mode crop` | vertical 9:16 export, crop to fill (4 s, silent source) |
| 02 | 02-square-crop\base-short_square_1080x1080.mp4 | `--input base-short.mp4 --preset square --mode crop` | square 1:1 export, crop (4 s) |
| 03 | 03-landscape-crop\base-short_landscape_1920x1080.mp4 | `--input base-short.mp4 --preset landscape --mode crop` | landscape 16:9 export, crop (4 s) |
| 04 | 04-portrait-crop\base-short_portrait_1080x1350.mp4 | `--input base-short.mp4 --preset portrait --mode crop` | portrait 4:5 export, crop (4 s) |
| 05 | 05-vertical-pad\base-square_vertical_1080x1920.mp4 | `--input base-square.mp4 --preset vertical --mode pad` | square source padded onto a vertical canvas with audio (6 s) |
| 06 | 06-square-pad-captions\base-square_square_1080x1080.mp4 | `--input base-square.mp4 --preset square --mode pad --captions captions.srt` | pad + burned-in captions from captions.srt (6 s) |
| 07 | 07-landscape-pad-title\base-portrait_landscape_1920x1080.mp4 | `--input base-portrait.mp4 --preset landscape --mode pad --title "Quarterly Update"` | portrait source padded into landscape with a title card (8 s) |
| 08 | 08-portrait-crop-both\base-portrait_portrait_1080x1350.mp4 | `--input base-portrait.mp4 --preset portrait --mode crop --captions captions.srt --title "Launch Day"` | captions and title together, crop mode (8 s) |
| 09 | 09-repeat-square-portrait-pad\base-short_square_1080x1080.mp4 | `--input base-short.mp4 --preset square --preset portrait --mode pad` | repeatable `--preset`: first of two exports from one run |
| 10 | 09-repeat-square-portrait-pad\base-short_portrait_1080x1350.mp4 | same run as 09 | repeatable `--preset`: second export (portrait) from the same run |

Count: 8 single-preset runs produced 8 files; run 09 produced 2 files with a repeated `--preset`; 10 files total.

Verification: all 10 MP4s pass `media-qa` (video present, expected resolutions; audio present in 05-08, "no audio" warnings for the exports of the silent base-short.mp4).

Note: `base_transform_overlay_adjust_speed_vertical_1080x1920.mp4` at the root of this folder was already there from another session's pipeline run and is not part of this set.

# media-qa examples

`media-qa` writes into the `--out` directory: `qa_report.json` + `qa_report.md` per run.

| # | file | options used | what it shows |
|---|------|--------------|---------------|
| 01 | 01-landscape\qa_report.json/.md | base-landscape.mp4 | 1280x720 12s video with audio - every check PASS |
| 02 | 02-portrait\qa_report.json/.md | base-portrait.mp4 | 720x1280 portrait video - resolution check reports the portrait size |
| 03 | 03-square\qa_report.json/.md | base-square.mp4 | 720x720 square video - all checks PASS |
| 04 | 04-short-silent\qa_report.json/.md | base-short.mp4 | silent 640x360 clip - `audio_stream` WARN, report still overall OK |
| 05 | 05-scenes\qa_report.json/.md | base-scenes.mp4 | 20s multi-scene clip - all checks PASS |
| 06 | 06-voice-audio\qa_report.json/.md | voice.wav | audio-only file - `video_stream` WARN |
| 07 | 07-music-audio\qa_report.json/.md | music.wav | audio-only file - `video_stream` WARN |
| 08 | 08-image-gradient\qa_report.json/.md | images\img-gradient.png | still image - `duration` 0.00s and `audio_stream` WARN |
| 09 | 09-strict-landscape\qa_report.json/.md | base-landscape.mp4 --strict | strict run on a clean file - still exit 0 because all checks PASS |
| 10 | 10-strict-scenes\qa_report.json/.md | base-scenes.mp4 --strict | strict run on the multi-scene clip |

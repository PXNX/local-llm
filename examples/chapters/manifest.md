# chapters examples

`chapters` writes into the `--out` directory: `<input>.chapters.json` + `<input>.youtube_chapters.txt`.

| # | file | options used | what it shows |
|---|------|--------------|---------------|
| 01 | 01-scenes-default\base-scenes.chapters.json/.youtube_chapters.txt | base-scenes.mp4 (defaults: scene 0.3, silence -30dB/0.8s, min-chapter 20) | 2 scene cuts detected, but min-chapter 20 collapses a 20s clip to one chapter |
| 02 | 02-scenes-threshold-0.1\... | base-scenes.mp4 --scene-threshold 0.1 | lower scene threshold - more sensitive scene detection |
| 03 | 03-scenes-threshold-0.6\... | base-scenes.mp4 --scene-threshold 0.6 | high threshold - only the strongest cut survives (1 scene) |
| 04 | 04-scenes-silence-20db\... | base-scenes.mp4 --silence-noise=-20dB --silence-min 0.5 | quieter noise floor + shorter silence window |
| 05 | 05-scenes-silence-45db\... | base-scenes.mp4 --silence-noise=-45dB --silence-min 1.5 | very quiet noise floor + long silence window |
| 06 | 06-scenes-min-chapter-5\... | base-scenes.mp4 --min-chapter 5 | chapters allowed every 5s - 3 chapters |
| 07 | 07-scenes-min-chapter-1\... | base-scenes.mp4 --min-chapter 1 | chapters every second - 3 chapters |
| 08 | 08-landscape-default\base-landscape.chapters.json/.youtube_chapters.txt | base-landscape.mp4 (defaults) | continuous 12s clip - no scenes/silences, one chapter |
| 09 | 09-landscape-min-chapter-1\... | base-landscape.mp4 --min-chapter 1 --scene-threshold 0.05 | aggressive thresholds on the continuous clip - still one chapter |
| 10 | 10-landscape-silence\... | base-landscape.mp4 --silence-noise=-25dB --silence-min 0.4 --min-chapter 0.5 | silence-driven candidates with a 0.5s chapter gap |

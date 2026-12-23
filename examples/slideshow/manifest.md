# slideshow examples

All outputs in this folder were produced with `local-llm-tools.exe slideshow` (`--out` is a folder containing `slideshow.mp4` + `slideshow.json`). The folder input is `sources\images\` (8 PNGs + logo.png). Each image is held for `--duration` seconds, so the output is `images x duration` plus roughly one second.

| # | file | options used | what it shows |
|---|---|---|---|
| 01 | 01-folder-default\slideshow.mp4 | `--input sources\images --duration 0.5` | whole folder as input, default 1920x1080 contain, no audio (5.0 s) |
| 02 | 02-folder-music\slideshow.mp4 | `--input sources\images --audio sources\music.wav --duration 0.5` | folder input with background music (5.0 s) |
| 03 | 03-list-voice\slideshow.mp4 | `--input img-red.png --input img-green.png --input img-blue.png --audio sources\voice.wav --duration 1` | explicit image list, voice-over audio (4.0 s) |
| 04 | 04-list-default\slideshow.mp4 | `--input img-gradient.png --input img-mandelbrot.png --input img-smpte.png --input img-testsrc.png --duration 1` | explicit list of 4 images, defaults, silent (5.0 s) |
| 05 | 05-fps60\slideshow.mp4 | 4 images `--duration 1.5 --fps 60` | 60 fps output (7.5 s), smooth palette transitions |
| 06 | 06-1280x720-music\slideshow.mp4 | 4 images `--audio sources\music.wav --duration 1 --width 1280 --height 720` | 720p canvas with music (5.0 s) |
| 07 | 07-720x1280-cover\slideshow.mp4 | 4 images `--duration 1 --width 720 --height 1280 --fit cover` | vertical canvas, cover fills/crops the images (5.0 s) |
| 08 | 08-640x360-cover\slideshow.mp4 | `logo.png`, `img-smpte.png`, `img-testsrc.png` `--duration 2 --width 640 --height 360 --fit cover` | small 360p canvas, cover fit, 8 s |
| 09 | 09-1080x1080-fps24\slideshow.mp4 | 4 images `--audio sources\voice.wav --duration 1 --fps 24 --width 1080 --height 1080` | square 1080p at 24 fps with voice-over (5.0 s) |
| 10 | 10-folder-vertical-cover\slideshow.mp4 | `--input sources\images --duration 0.5 --width 1080 --height 1920 --fit cover --fps 24` | folder input on a vertical canvas with cover fit (5.0 s) |

Verification: all 10 MP4s pass `media-qa` (video present, expected resolutions; audio present exactly in runs 02, 03, 06, 09; "no audio" warnings elsewhere are expected).

Note: run 05 was first made with `--duration 2` and came out at ~10 s, so it was rerun with `--duration 1.5` to stay within 2-8 s.

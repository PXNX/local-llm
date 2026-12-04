# Flows

Flows are Python scripts with GUI forms and `.bat` wrappers. Most heavy flows run through ComfyUI's embedded Python.

## Main flows

| Flow | Script | Output |
|---|---|---|
| Image / text to video | `img2video/make_video.py` | MP4 clips |
| Stickers | `stickers/make_stickers.py` | Transparent WebP stickers |
| Animate stickers | `stickers/animate_stickers.py` | Animated WebM stickers |
| Characters | `characters/make_characters.py` | Character screenshots/assets |
| Caricatures | `caricatures/make_caricatures.py` | Caricature image sets |
| Comedy | `comedy/make_comedy.py` | Comedy sketch video + script/project files |
| Top 5 videos | `topvideos/make_top5.py` | Ranked compilation video |
| Sound FX | `soundfx/make_soundfx.py` | Generated audio/effects |
| Media QA | `qa/check_media.py` | JSON + Markdown QA/delivery report |
| Audio Mix / Ducking | `audio/mix_audio.py` | Mixed audio with ducking/fades/loudnorm |
| Thumbnail / Poster | `thumbnail/make_thumbnail.py` | Branded thumbnail/poster variants |
| Storyboard / Shotlist | `storyboard/make_storyboard.py` | Storyboard JSON + contact sheet PNG |
| Asset Library / Tagger | `assets/scan_assets.py` | Asset manifest JSON/CSV/Markdown + duplicate report |
| Podcast / Voiceover | `podcast/make_podcast.py` | Narrated audio + SRT + chapters |
| Social Export Pack | `social/export_social.py` | Social preset video exports with captions/title/brand |
| Auto-Subtitle / Caption | `captions/make_captions.py` | SRT/ASS captions, optional transcription, optional burn-in |
| Localization Pack | `localize/localize_pack.py` | Translated SRT files + localization manifest |
| Batch Pipeline Presets | `pipeline/run_pipeline.py` | Sequential scripted pipeline run + report |
| Gallery Export | `gallery/make_gallery.py` | Browsable HTML gallery with thumbnails |
| Auto-Chapters / Highlights | `chapters/make_chapters.py` | Scene/silence chapter markers + YouTube chapters |
| Video Compare | `compare/make_compare.py` | Side-by-side/stacked video comparison |
| Slideshow Maker | `slideshow/make_slideshow.py` | Image slideshow video with optional music |
| Frame Extractor | `extract/extract_frames.py` | Video frames + optional contact sheet |
| Edit: Trim/Cut | `trim/trim_video.py` | Trim video by start/end/duration |
| Edit: Merge/Concat | `merge/merge_videos.py` | Join videos in order |
| Edit: Transform | `transform/transform_video.py` | Resize/crop/rotate/flip video |
| Edit: Speed/Reverse | `speed/speed_video.py` | Speed, reverse, boomerang |
| Edit: Text/Overlay | `overlay/overlay_video.py` | Text/logo/watermark overlay |
| Edit: Color/Filters | `adjust/adjust_video.py` | Brightness/contrast/saturation/fades |
| Edit: Audio | `audioedit/audio_edit.py` | Replace/mix/mute/extract audio |
| Video Editor | `editor/edit_video.py` | All-in-one trim/transform/color/overlay/audio/export |
| Brand Kit | `video/brand_kit.py` | `brand_kit.json` CI defaults |
| Video Producer | `video/produce.py` | Template-driven branded videos |

## Brand Kit / CI

Brand Kit creates `brand_kit.json` (colors, fonts, logo, handle, outro/CTA, defaults). Flows with brand-kit support can pass it through:

- Comedy: handle/outro/logo/end-card CI defaults.
- Video Producer: template CI embedding.
- Image to video / Stickers / Animate / Top 5: optional brand-kit arg and basic logo/handle overlay.

## Comedy

Comedy supports script-first workflow (`script.json`), character library/rigs, scene timeline editing, selective rerender (`--rerender-scenes`), and force rerender. The GUI includes Character Lab (rig detect/load/save, manifest voice/tags/notes, mouth-test playback) and Scene Timeline/beat editor.

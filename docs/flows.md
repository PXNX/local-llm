# Flows

Flows are Python scripts with GUI forms and `.bat` wrappers. Most heavy flows run through ComfyUI's embedded Python.

```mermaid
flowchart LR
    Form[GUI form] -->|runs| Kind{Flow kind?}
    Kind -->|python| Py[workflows/ script]
    Kind -->|rust_tool| Cli[local-llm-tools]
    Py --> Comfy[ComfyUI embedded Python]
    Py --> Store[(MODELS_DIR)]
    Comfy --> Out[Video / image / audio]
    Cli --> Out
```

## Main flows

| Flow | Script | Output |
|---|---|---|
| Image / text to video | `workflows/img2video/make_video.py` | MP4 clips |
| Stickers | `workflows/stickers/make_stickers.py` | Transparent WebP stickers |
| Animate stickers | `workflows/stickers/animate_stickers.py` | Animated WebM stickers |
| Characters | `workflows/characters/make_characters.py` | Character screenshots/assets |
| Caricatures | `workflows/caricatures/make_caricatures.py` | Caricature image sets |
| Comedy | `workflows/comedy/make_comedy.py` | Comedy sketch video + script/project files |
| Top 5 videos | `workflows/topvideos/make_top5.py` | Ranked compilation video |
| Sound FX | `workflows/soundfx/make_soundfx.py` | Generated audio/effects |
| Media QA | `workflows/qa/check_media.py` | JSON + Markdown QA/delivery report |
| Audio Mix / Ducking | `workflows/audio/mix_audio.py` | Mixed audio with ducking/fades/loudnorm |
| Thumbnail / Poster | `workflows/thumbnail/make_thumbnail.py` | Branded thumbnail/poster variants |
| Storyboard / Shotlist | `workflows/storyboard/make_storyboard.py` | Storyboard JSON + contact sheet PNG |
| Asset Library / Tagger | `workflows/assets/scan_assets.py` | Asset manifest JSON/CSV/Markdown + duplicate report |
| Podcast / Voiceover | `workflows/podcast/make_podcast.py` | Narrated audio + SRT + chapters |
| Social Export Pack | `workflows/social/export_social.py` | Social preset video exports with captions/title/brand |
| Auto-Subtitle / Caption | `workflows/captions/make_captions.py` | SRT/ASS captions, optional transcription, optional burn-in |
| Localization Pack | `workflows/localize/localize_pack.py` | Translated SRT files + localization manifest |
| Batch Pipeline Presets | `workflows/pipeline/run_pipeline.py` | Sequential scripted pipeline run + report |
| Gallery Export | `workflows/gallery/make_gallery.py` | Browsable HTML gallery with thumbnails |
| Auto-Chapters / Highlights | `workflows/chapters/make_chapters.py` | Scene/silence chapter markers + YouTube chapters |
| Video Compare | `workflows/compare/make_compare.py` | Side-by-side/stacked video comparison |
| Slideshow Maker | `workflows/slideshow/make_slideshow.py` | Image slideshow video with optional music |
| Frame Extractor | `workflows/extract/extract_frames.py` | Video frames + optional contact sheet |
| Edit: Trim/Cut | `workflows/trim/trim_video.py` | Trim video by start/end/duration |
| Edit: Merge/Concat | `workflows/merge/merge_videos.py` | Join videos in order |
| Edit: Transform | `workflows/transform/transform_video.py` | Resize/crop/rotate/flip video |
| Edit: Speed/Reverse | `workflows/speed/speed_video.py` | Speed, reverse, boomerang |
| Edit: Text/Overlay | `workflows/overlay/overlay_video.py` | Text/logo/watermark overlay |
| Edit: Color/Filters | `workflows/adjust/adjust_video.py` | Brightness/contrast/saturation/fades |
| Edit: Audio | `workflows/audioedit/audio_edit.py` | Replace/mix/mute/extract audio |
| Video Editor | `workflows/editor/edit_video.py` | All-in-one trim/transform/color/overlay/audio/export |
| Brand Kit | `workflows/video/brand_kit.py` | `brand_kit.json` CI defaults |
| Video Producer | `workflows/video/produce.py` | Template-driven branded videos |

## Brand Kit / CI

Brand Kit creates `brand_kit.json` (colors, fonts, logo, handle, outro/CTA, defaults). Flows with brand-kit support can pass it through:

- Comedy: handle/outro/logo/end-card CI defaults.
- Video Producer: template CI embedding.
- Image to video / Stickers / Animate / Top 5: optional brand-kit arg and basic logo/handle overlay.

## Comedy

Comedy supports script-first workflow (`script.json`), character library/rigs, scene timeline editing, selective rerender (`--rerender-scenes`), and force rerender. The GUI includes Character Lab (rig detect/load/save, manifest voice/tags/notes, mouth-test playback) and Scene Timeline/beat editor.

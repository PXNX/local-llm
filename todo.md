# Autonomous TODO / Ideas / Self-Q&A

## Operating mode
- Iterate feature-by-feature, keep checks green, commit own changes only.
- Use this file as backlog, decision log, and self-Q&A.
- Manage versions nicely: release only at meaningful milestones via release flow.

## Backlog

- [x] 1. **Media QA / Delivery Check** - ffprobe/ffmpeg checks, JSON+Markdown report.
- [x] 2. **Audio Mix / Ducking** - voiceover + music bed + SFX, ducking/fades/loudnorm.
- [x] 3. **Thumbnail / Poster Generator** - branded thumbnail/poster variants with brand kit.
- [x] 4. **Storyboard / Shotlist** - script/topic -> storyboard JSON + contact sheet PNG.
- [x] 5. **Podcast/Voiceover Studio** - script/text to narrated audio with chapters, music bed, loudness normalization, optional SRT.
- [x] 6. **Auto-Subtitle/Caption** - input video/audio -> local transcription -> SRT/VTT/burned captions.
- [x] 7. **Social Export Pack** - one video -> vertical/square/landscape/portrait exports with captions/title/brand kit.
- [x] 8. **Asset Library/Tagger** - scan outputs/assets, metadata/tags, duplicates, manifest.
- [x] 9. **Batch Pipeline Presets** - multi-step pipeline across flows, queued with shared context.
- [x] 10. **Localization Pack** - transcript/translation -> dubbed/subtitled variants + localized metadata.

## In progress

- [x] GUI/UX polish iteration (initial): confetti physics, progress shimmer, pulsing live dots, animated notices, home setup progress.
- [ ] More GUI enhancements: animated flow cards, queue micro-interactions, richer run feedback.
- [ ] Add new high-value workflows/enhancements; keep iterating on GUI polish and reliability.

## New ideas backlog

- [x] **Slideshow Maker** - images/folders + optional audio -> slideshow video.
- [x] **Frame Extractor** - extract frames/contact sheet from video.

- [x] **Contact Sheet / Gallery Export** - generate browsable HTML gallery for outputs/assets.
- [x] **Video Compare / QA Diff** - side-by-side compare, waveform/loudness, frame diff.
- [ ] **Prompt Library / Preset Manager** - reusable prompt/preset packs across flows.
- [x] **Auto-chapter Highlights** - detect scene/audio changes and emit chapter markers.
- [ ] **GUI physics polish** - springy list reorder, animated card entrance, completion pulse.

## Decision log

- 2026-12-03: Started autonomous iteration. Implemented Media QA.
- 2026-12-03: Implemented Audio Mix/Ducking.
- 2026-12-03: Implemented Thumbnail/Poster Generator.
- 2026-12-03: Implemented Storyboard/Shotlist.
- 2026-12-03: Started 12h GUI/UX iteration. Added confetti/particles physics, progress shimmer, pulsing live dots, animated notices.
- 2026-12-03: Bumped to v0.3.0 with 4 new workflows + GUI animation/polish features.
- 2026-12-03: Implemented Asset Library/Tagger workflow (scan, metadata, tags, duplicates, manifests).
- 2026-12-03: Implemented Podcast/Voiceover Studio workflow (script->narration, chapters, SRT, music bed).
- 2026-12-03: Implemented Social Export Pack workflow (preset exports, crop/pad, captions/title/brand).
- 2026-12-03: Implemented Auto-Subtitle/Caption workflow (SRT/ASS, optional faster-whisper transcription, burn-in).
- 2026-12-03: Released v0.5.0 (Social Export Pack, Auto-Subtitle/Caption).
- 2026-12-03: Implemented Localization Pack workflow (LLM-translated SRT + manifest).
- 2026-12-03: Implemented Batch Pipeline Presets workflow (JSON pipeline runner + GUI flow).
- 2026-12-03: Released v0.6.0 (Localization Pack, Batch Pipeline Presets, LLM task fix, GUI pulse).
- 2026-12-03: Implemented Gallery Export workflow (HTML gallery + thumbnails).
- 2026-12-03: Released v0.7.0 (Gallery Export, more GUI micro-interactions).
- 2026-12-04: Implemented Auto-Chapters/Highlights workflow (scene/silence markers).
- 2026-12-04: Released v0.8.0 (Auto-Chapters/Highlights, livelier GUI indicators).
- 2026-12-04: Implemented Video Compare workflow (side-by-side/stacked).
- 2026-12-04: Released v0.9.0 (Video Compare, completion glow/success status).
- 2026-12-04: Implemented Slideshow Maker workflow (images to video slideshow).
- 2026-12-04: Implemented Frame Extractor workflow (frames/contact sheet).
- 2026-12-04: Released v0.10.0 (Slideshow Maker, Frame Extractor).
- 2026-12-04: Released v0.11.0 (video editing suite, Rust services/tests).
- 2026-12-03: Released v0.4.0 (Asset Library, Podcast/Voiceover, tile hover animation).


- [x] **Video editing suite** - Trim/Cut, Merge/Concat, Transform, Speed/Reverse, Text/Overlay, Color/Filters, Audio Edit flows + scripts + bats + tests.

- [x] **Repo restructure** - moved Python workflow directories under `workflows/` and updated GUI/launchers/tests/docs paths.

## Rust services

- [x] `tools/` Rust CLI crate with asset-scan, media-qa, chapters, gallery services.
- [x] Python workflow delegation to Rust tools when binary is available.
- [x] Rust unit/integration tests and Python e2e smoke tests.
- [ ] Move more ffmpeg-heavy/report flows to Rust where practical.
- [ ] Add GUI-native Rust service status/build button.

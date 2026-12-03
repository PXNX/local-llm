# Autonomous TODO / Ideas / Self-Q&A

## Operating mode
- Iterate feature-by-feature, keep checks green, commit own changes only.
- Use this file as backlog, decision log, and self-Q&A.
- Manage versions nicely: release only at meaningful milestones via release flow.

## Backlog

- [x] 1. **Media QA / Delivery Check** - ffprobe/ffmpeg checks, JSON+Markdown report, GUI flow + script + bat.
- [x] 2. **Audio Mix / Ducking** - voiceover + music bed + SFX, sidechain ducking, fades, loudnorm, GUI flow + script + bat.
- [ ] 3. **Podcast/Voiceover Studio** - script/text to narrated audio with chapters, music bed, loudness normalization, optional SRT.
- [ ] 4. **Auto-Subtitle/Caption** - input video/audio -> local transcription -> SRT/VTT/burned captions.
- [ ] 5. **Social Clip Pack** - long video -> highlight segments -> vertical/landscape clips with captions/title cards.
- [ ] 6. **Thumbnail/Poster Generator** - title/topic/image -> thumbnail/poster variants with brand kit.
- [ ] 7. **Storyboard/Shotlist** - script/topic -> storyboard JSON + frames/prompts + contact sheet.
- [ ] 8. **Asset Library/Tagger** - scan outputs/assets, metadata/tags, duplicates, manifest.
- [ ] 9. **Batch Pipeline Presets** - multi-step pipeline across flows, queued with shared context.
- [ ] 10. **Localization Pack** - transcript/translation -> dubbed/subtitled variants + localized metadata.

## In progress

- [ ] Pick next: Thumbnail/Poster Generator (PIL/brand kit, no heavy models) or Storyboard/Shotlist.

## Decision log

- 2026-12-03: Started autonomous iteration. Implemented Media QA (low dependency, high utility).
- 2026-12-03: Implemented Audio Mix/Ducking (ffmpeg, reusable building block).

# Autonomous TODO / Ideas / Self-Q&A

## Operating mode
- Iterate feature-by-feature, keep checks green, commit own changes only.
- Use this file as backlog, decision log, and self-Q&A.
- Manage versions nicely: release only at meaningful milestones via release flow.

## Self-Q&A (running)

### Q: What makes a "fully new workflow" valuable here?
A: It should fit the local-llm GUI+script pattern, use existing model/storage conventions, produce useful outputs, and be runnable from `.bat`/GUI with clear inputs/outputs.

### Q: What are the highest-impact gaps/opportunities?
A: Batch/automation workflows, content repurposing, social/media packaging, dataset/asset management, evaluation/QA, and pipeline orchestration across existing flows.

### Q: How to avoid scope creep?
A: Implement one workflow end-to-end (script + GUI flow + docs + checks + commit) before starting next. Prefer reusable building blocks.

### Q: Versioning strategy?
A: No release per feature. Batch several solid workflows/fixes, then bump patch/minor. Current released: v0.2.2. Next likely v0.3.0 when there is a meaningful workflow bundle.

## Backlog

- [x] 1. **Media QA / Delivery Check** - ffprobe/ffmpeg checks, JSON+Markdown report, GUI flow + script + bat. (done)
- [ ] 2. **Podcast/Voiceover Studio** - script/text to narrated audio with chapters, music bed, loudness normalization, optional SRT; outputs mp3/wav + srt.
- [ ] 3. **Auto-Subtitle/Caption** - input video/audio -> local transcription -> SRT/VTT/burned captions; brand kit styling.
- [ ] 4. **Social Clip Pack** - long video -> highlight segments -> vertical/landscape clips with captions/title cards/brand kit.
- [ ] 5. **Thumbnail/Poster Generator** - title/topic/image -> thumbnail/poster variants with brand kit.
- [ ] 6. **Storyboard/Shotlist** - script/topic -> scene-by-scene storyboard JSON + frames/prompts + contact sheet.
- [ ] 7. **Asset Library/Tagger** - scan outputs/assets, generate metadata/tags, search/filter, duplicates, manifest.
- [ ] 8. **Batch Pipeline Presets** - multi-step pipeline across flows, queued with shared context.
- [ ] 9. **Music Bed / SFX Mixer** - voiceover + music + SFX with ducking/fades/loudness targets.
- [ ] 10. **Localization Pack** - transcript/translation -> dubbed/subtitled variants + localized metadata.

## In progress

- [ ] Pick next: Podcast/Voiceover Studio or Music Bed/SFX Mixer (both ffmpeg/audio, feasible locally).

## Decision log

- 2026-12-03: Started autonomous iteration. Created backlog. Implemented Media QA first (low dependency, high utility).

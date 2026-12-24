---
name: cartoon-studio
description: Turns a rough video idea into a finished short video with the local cartoon studio - the user only gives the idea (and optionally the characters), the agent writes the script, dialogue, characters, scenes, sound effects, renders and commits it. ALWAYS use whenever the user asks for a cartoon, a short, an animated video, a funny clip, a video about X, "make a video of ...", "another cartoon", "animate this idea", a new episode, or a 3D short/film (Blender + Three.js); also when editing, re-rendering, re-voicing or fixing an existing cartoon or video.
---

# Cartoon Studio: idea in, finished video out

The user supplies a **rough idea** and may **predefine characters** (names, looks, who speaks like what).
Everything else is the agent's job: story, cast designs, dialogue, staging, animation, voices, music, SFX,
rendering, visual checks, and committing the result. Do not ask follow-up questions unless the idea is
truly unusable; decide, verify visually, and deliver.

All 2D work lives in `examples/cartoons/`. Run commands from that folder with the embedded Python
`C:\dev\local-llm\ComfyUI_windows_portable\python_embeded\python.exe` (it is the only Python; there is no
system Python and no script dir on sys.path).

## The one-command pipeline (`studio.py`)

```powershell
$py = "C:\dev\local-llm\ComfyUI_windows_portable\python_embeded\python.exe"   # from examples/cartoons
& $py studio.py new "A llama who runs the office coffee machine" --title "The Llama Barista" `
      --characters "Bella: tiny office worker, blue hoodie; Otto: barista llama, tall" --portrait
& $py studio.py check   cartoon_22.py          # static checks (timings, voices, emotions, SFX kinds, cast)
& $py studio.py prepare cartoon_22.py          # speaks lines, writes the acting manifest, flags overlaps
& $py studio.py stills  cartoon_22.py 2.0,15.5 --portrait    # PNGs in _check/ - read them to verify
& $py studio.py make    cartoon_22.py --portrait             # prepare -> 60 fps render -> audio mix -> verify
& $py studio.py verify  cartoon_22.py
& $py studio.py list
```

`new` picks the next `cartoon_NN.py` number and writes a working skeleton (title card, three cast presets,
one example scene, SFX note, LINES template). Landscape 1920x1080 is the default; pass `--portrait` for
1080x1920 shorts (vertical if the user says short/reel/vertical/tiktok, otherwise landscape).

## What the agent writes into `cartoon_NN.py`

Read `cartoon_15.py` (full-feature reference) and `freeonis_lib.py` (kit) before writing. The optimizations
every new video must keep:

- **Length & structure**: 60.0 s exactly (sum of `SCENES`). 5-9 scenes: title card (`card(...)`), setup,
  escalation, twist, payoff/ending (`impact_text(... "THE END")`). Vary staging: wide two-shots, closeups
  (`closeup(...)`), reaction cuts, different backgrounds (`wall_bg`, `sky_bg`, `studio_bg`, custom props).
- **Cast**: 3+ visually distinct `Humanoid(...)` presets unless the user predefined the cast, then use
  exactly those (names/appearance in `--characters`). Vary skin, shirt, hair colour, `hair_style` (short,
  spiky, bun, long, curly, bald, ponytail, pigtails, mohawk), `hat` (cap, beanie, top), `beard`, `glasses`,
  size `r`. Each character gets its own voice (`kokoro:<voice>`, `supertonic:<style>`, `sapi:<voice>`).
- **Dialogue**: 12-18 lines, conversational, with full sentences and punctuation (commas, questions,
  exclamations, ellipses) - the engine intones clauses from punctuation. Each line:
  `(global_seconds, "text", VOICE, "emotion")`. Global time = scene start + the subtitle window start
  in that scene. Emotions: neutral, happy, excited, curious, nervous, shock, angry, smug, deadpan, sad,
  whisper. Pick the emotion that fits the words; keep subtitles (`subtitle(...)`) matched to the same
  windows. `prepare` flags any line overlapping the previous one - shorten the earlier line or move the
  next one later and re-run `prepare` until it is clean.
- **Acting**: `ACT = Acting(__file__)`; every speaking character draws with `**ACT.face(t, VOICE)` so
  mouths follow the real loudness envelope and faces change mood per line; listeners react via the same
  call (it returns listening/idle when they are not the speaker). Still update `mood=` as a fallback for
  reacting to someone else's line. Use `look=(x, y)` and `flip=` to aim them at the speaker.
- **Smooth movement & poses**: animate with `poses(t, [(t0, {"arm_r": 0.0, "lean": 0.0}), ...])` keyframe
  blending (arm_l, arm_r, lean, nod, walk, look...) instead of snapping; use the gesture presets
  (`gesture="wave"|"point"|"shrug"|"think"|"cheer"|"facepalm"|"talky"`), `walk=` for gait, `bounce=`
  for hops, `ease(...)`/`pop(...)`/`enter(...)` for entrances and hits. Poses should match the words
  (point when accusing, lean in when curious, shrug when unsure, facepalm on the punchline...).
- **SFX**: sparse `SFX = [(global_seconds, kind), ...]` cues matched to visible action (footsteps on a
  walk-in, pop on a door/lid, whoosh, thud on an impact, ding on THE END, coin, magic, laser, powerup,
  glitch, warp, impact). Kinds are validated by `check` against `SFX_KINDS` in `cartoon_audio.py`.
  No cue unless something on screen actually makes that sound; keep the mix subtle.
- **Music**: automatic per-scene mood from each scene's line emotions (`scene_sections`/`EMOTION_MOOD`),
  with CC0 jingles/stings from `_assets/` (downloaded by `assets.py`). Nothing to wire.
- **Quality**: 60 fps (`studio.py` defaults to `CARTOON_FPS=60`), full supersampling via `cartoon_lib`.
- **Verify visually**: after `prepare`, render stills at key moments (`studio.py stills ...`) and actually
  read the PNGs - check faces/expressions, framing, overlaps, text readability, character placement, and
  that every character looks as intended. Fix and repeat. Then `make` and `verify` (expect 60 fps, audio
  yes, ~60 s). If a still shows an unexpected composition, adjust the scene and re-check before rendering.
- **Commit** script + mp4 as one feature: `feat(cartoons): <what the cartoon does>` (body explains), only
  stage your own files.

## 3D films (Blender + Three.js)

For a cinematic 3D request (e.g. "a 2 minute movie about ..."), build it in `examples/lilith/` style, not
with the 2D kit:

- Tools are not on PATH: Blender at `C:\dev\tools\blender-4.5.18-windows-x64\blender.exe`, Node.js at
  `C:\dev\tools\node-v26.15.1-win-x64\` (npm there too). Run Blender headless:
  `cmd /c "...blender.exe -b --factory-startup -P script.py > log 2>&1"`. Note: the bundled
  `ucrtbase.dll` in the Blender folder was removed because it crashed startup.
- Model assets procedurally from primitives in Python (see `lilith_cat.py`, `lilith_sets.py`); pose via
  object hierarchies and keyframes; render with EEVEE Next (1280x720, 8 samples ≈ 2 s/frame; budget
  render time). Use Three.js via npm for an interactive companion/viewer of the same exported glTF scene
  (`bpy.ops.export_scene.gltf`) or for title/UI cards.
- Add sound with the studio's audio modules (TTS for narration/dialogue, `cartoon_audio` music/SFX packs).
- Commit code + assets per feature; keep the final mp4 in the examples folder.

## Rules of engagement

- Don't ask the user for input on story, names, designs, voices, timing or music - decide, verify, commit.
- If the user only says "make another cartoon about X", go straight to `studio.py new` with a title you
  pick and run the full loop through `make`.
- Re-renders after script changes: `prepare` (if lines changed) then `make`; stale `_speech/` manifests
  rebuild automatically. Keep `SCENES` summing to 60.0 and subtitle windows aligned with `LINES`.
- Never edit `_assets/`, `_speech/`, `_check/` into git (ignored).

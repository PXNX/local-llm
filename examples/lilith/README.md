# LILITH — a 120 second short film (Blender + Three.js)

Lilith is a fluffy cream seal-point cat with a dark seal mask over the eyes
and nose bridge, dark ears and mitten paws, a big ivory chest ruff, and round
sky-blue eyes. The film is one continuous 120 s timeline split across three renderers:

| Time | Part | Made with | Frames |
|---|---|---|---|
| 0.0 – 7.0 s | Title: night façade, camera glides through the window into the lamplit room | Three.js (`web/`) | `_frames_web/intro/0000..0209.png` |
| 7.0 – 113.0 s | The film: day on the sofa → ball → window → moth → night under the moon | Blender (`lilith_film.py`) | `_frames/f_0001..3180.png` |
| 113.0 – 120.0 s | Outro: cat under the moonlit window, credits | Three.js (`web/`) | `_frames_web/outro/0000..0209.png` |

All parts are 1280×720 at 30 fps; the audio is `lilith_audio.wav`
(120.0 s, 21 narration lines, 10 music sections, 18 SFX cues) generated on the
same timeline, so picture and sound line up by construction.

## Files

| File | Role |
|---|---|
| `lilith_cat.py` | Procedural cat puppet (plush cream seal-point: seal mask, ears, round sky-blue eyes with a concentric eyelid shell, paws, plume tail, soft clumped strand fur, fluff, vertex colours) and render helpers |
| `lilith_sets.py` | The apartment set (sofa, rug, coffee table, window wall, curtains, lamp, plant, night sky + moon) and day/night lighting |
| `lilith_film.py` | Film script: keyed acting (sit, crouch, leap, sprawl, stalk, swat, curl), ball/moth motion, cameras, day→night, `--stills`, `--frames`, `--export-glb` |
| `lilith_audio.py` | Soundtrack: narration via `cartoon_audio.speech_track`, mood score via `compose`, SFX/`stings` → `lilith_audio.wav` |
| `lilith.glb` | Static night-time snapshot of the set + cat + moon + lights exported from Blender for Three.js |
| `web/` | Three.js title/outro renderer and interactive viewer (`index.html`, `main.js`, `capture.mjs`), `three` via npm |
| `assemble.py` | Concatenates the three frame sets, muxes the soundtrack, verifies with ffprobe, extracts check stills |

Lilith's eyes are rigged in `lilith_cat.py`: `EYE_*` sets the eyeball size and
blue colour, and `lid_pose(eyes)` drives the eyelids (0 = shut, 1 = wide open).
Each eyelid is a shell concentric with its eyeball: at the open pose it is
scaled right down and tucked inside the eyeball (`LID_OPEN_K`), while shutting
swells it evenly over the eyeball (`LID_CLOSED_K`). `lilith_film.py` bakes the
lid pose and the per-frame visibility of lids, pupils and glints; the open pose
is what `lilith.glb` exports for Three.js.

## Fur/look notes (current)

- Coat is built from clumped strand locks (`scatter_fur` in `lilith_cat.py`): per-clump sway/length/curl with droop so locks read as soft plush instead of spiky tips; roots sit slightly outside the base mesh so the dark coat doesn't get buried.
- Seal-point palette/markings: pale ivory muzzle/chest/ruff/belly, grey-fawn saddle/back and haunches, broad dark seal mask over forehead/bridge/temples/eye patches, dark seal ears (pink inner + pale tufts), seal mittens fading up the legs, and a bushy grey-brown plume tail.
- Eyes: large round sky-blue irises with round pupils/glints (rig unchanged, slightly larger/brighter in the latest pass).
- Three.js viewer (`web/main.js`) restores the fur sheen weight (0.22) after glTF export, because the exported sheen tint otherwise washes the dark seal coat pale.
- The current `lilith.mp4` was rendered from the plush-fur pass; the latest mask/eye/ruff tweak is in the studio renders (`cat_test.png`/side/back) and can be baked into the film by re-running the frame render + `assemble.py`.

## Rebuilding the film

Run everything from `examples/lilith/` unless noted. Python is always
`ComfyUI_windows_portable/python_embeded/python.exe`.

```powershell
# 1. soundtrack (writes lilith_audio.wav)
..\..\ComfyUI_windows_portable\python_embeded\python.exe lilith_audio.py

# 2. Three.js frames (first time: cd web; npm install)
cd web
node capture.mjs --shot intro --out ../_frames_web
node capture.mjs --shot outro --out ../_frames_web
cd ..

# 3. Blender frames (exporter scene for Three.js is refreshed from the same script)
C:\dev\tools\blender-4.5.18-windows-x64\blender.exe -b --factory-startup -P lilith_film.py -- --export-glb lilith.glb
C:\dev\tools\blender-4.5.18-windows-x64\blender.exe -b --factory-startup -P lilith_film.py -- --frames _frames

# 4. assemble + verify -> lilith.mp4 (add --stills for _check/*.png)
..\..\ComfyUI_windows_portable\python_embeded\python.exe assemble.py --stills
```

Preview stills without a full render:
`blender ... -P lilith_film.py -- --stills 9.5,24,50,69,100,110` writes to `_stills/`.

## Three.js (`web/`)

- `index.html` — interactive OrbitControls viewer (default): orbit around
  Lilith in the night room; title splash dissolves to a corner brand.
- `index.html?shot=intro&capture=1` / `?shot=outro&capture=1` — deterministic
  timeline driven through `window.__renderAt(t)`, captured frame by frame by
  `capture.mjs` (headless Edge + DevTools protocol, no Puppeteer needed).
- `node capture.mjs --shot intro --times 1.4,2.6,5.4,6.3 --out ../_stills_web`
  renders single check stills instead of the full 210-frame sequence.

The Three.js scene re-lights the GLB for night: the exported daylight lights
are disabled, a cool directional moon (with shadows) shines through the window
onto the rug, the lamp glows warm, the moon sits in the top-right pane, and
the cat, moth, wings, dust and stars are animated as pure functions of `t`.

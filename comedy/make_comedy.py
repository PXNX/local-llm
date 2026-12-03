"""Political comedy cartoon sketches in the style of freeonis: an LLM writes the sketch, the other
flows provide the cast (caricatures from flow 7, objects from flow 8, optionally the screenshots of
flow 6, sounds of flows 5 and 9), Kokoro (or Audio8-TTS / Breeze TTS 2, --voice-engine) speaks the lines and
everything is animated as a cutout
cartoon: squash & stretch while talking, cuts between wide shots and close-ups, entrances, jumps,
falls, drones hitting refineries, explosions, subtitles, an end card.

Pipeline: 1. write (LLM -> script.json, editable) 2. cast (existing drawings, missing ones drawn
with FLUX.1 in ComfyUI if it runs, else placeholders) 3. voices (Kokoro-82M, local) 4. timeline
5. sound mix 6. render (parallel, H.264) -> MP4 + thumbnail.

Usage (via 12-comedy.bat / 12-comedy-preview.bat, which use ComfyUI's embedded Python):
  12-comedy.bat --topic "Trump wants to buy Greenland" [--cast Trump --cast "Mette Frederiksen"]
  12-comedy-preview.bat --topic "..."           480p 30 fps, quick check of the timing
  12-comedy.bat --script comedy\\out\\<name>\\script.json   render an (edited) script in 1080p 60 fps
  12-comedy.bat ... --art svg                    vector drawings (traced once, sharp close-ups)
  12-comedy.bat --topic "..." --cast Trump --save-cast   keep the characters (picture, personality, voice)
Result: comedy/out/<title>/<title>.mp4 (+ _preview.mp4, _thumbnail.jpg, script.json, script.txt)

Kept between sketches (comedy/library.py): saved characters look and sound the same in every sketch, a
place's background is drawn once. Rendering again after editing script.json only renders the scenes that
changed, and a cancelled render continues where it stopped.
"""
import argparse
import datetime as dt
import json
import os
import random
import shutil
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(REPO))
from common import llm  # noqa: E402

import cast as cast_mod  # noqa: E402
import library  # noqa: E402
import render  # noqa: E402
import scene as scene_mod  # noqa: E402
import sound  # noqa: E402
import timeline  # noqa: E402
import voice  # noqa: E402
import writer  # noqa: E402

QUALITY = {  # (short side, fps, x264 preset, crf)
    "final": (1080, 60, "medium", 18),
    "preview": (480, 30, "veryfast", 26),
}


def known_names():
    names = []
    for folder in (cast_mod.CARICATURES, cast_mod.SCREENSHOTS):
        if folder.is_dir():
            for d in sorted(folder.iterdir()):
                if d.is_dir() and not d.name.startswith(("_", "character_")):
                    names += [s.name for s in d.iterdir() if s.is_dir() and (s / "cutout.png").exists()] or [d.name]
    return sorted(set(n.replace("_", " ") for n in names))


def parse_cast(values):
    """--cast values -> (names, {name: picture}): "Trump" or "Trump=C:\\...\\cutout.png" (a file or a folder)."""
    names, images = [], {}
    for v in values:
        name, _, pic = v.partition("=")
        name, pic = name.strip(), pic.strip().strip('"')
        if not name:
            continue
        names.append(name)
        if pic:
            if not Path(pic).exists():
                sys.exit(f"--cast {name}: picture not found: {pic}")
            images[name] = str(Path(pic).resolve())
    return names, images


def bind_images(script, images):
    """Gives the cast members named in --cast Name=picture their picture (script.json "image")."""
    bind(script, images, "image")


def bind(script, values, key):
    """Sets cast member `key` in script.json for the names in values ({name: value})."""
    for name, value in values.items():
        k = writer._key(name)
        m = next((m for m in script["cast"] if k in (writer._key(m["name"]), writer._key(m["who"]))), None) or \
            next((m for m in script["cast"] if k.split()[-1] in writer._key(m["name"] + " " + m["who"]).split()), None)
        if m is None:
            print(f"[cast   ] {name} is not in the sketch, its {key} is unused")
        else:
            m[key] = value


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--topic", help="what the sketch is about, e.g. \"Putin explains the refinery fires\"")
    ap.add_argument("--script", type=Path, help="render this script.json (written earlier, maybe edited) instead of writing a new one")
    ap.add_argument("--cast", action="append", default=[], help="character to use (repeatable), e.g. --cast Trump; "
                    "Name=picture uses that drawing instead of a caricature, e.g. --cast \"Trump=characters\\out\\"
                    "Trump\\x_cutout.png\" (a PNG/WebP/SVG, or a folder: per face by file name, else cycled)")
    ap.add_argument("--personality", action="append", default=[], metavar="NAME=TEXT",
                    help="how a character talks and behaves (repeatable), e.g. --personality \"Trump=boastful, "
                    "repeats himself\" - shapes the dialogue and the voice; kept in script.json")
    ap.add_argument("--lang", default="English", help="dialogue language (default English; Kokoro: English, Spanish, "
                    "French, Italian, Portuguese, Hindi, Japanese, Chinese - others use the Windows voices, or "
                    "--voice-engine hf with Audio8-TTS for 23 languages)")
    ap.add_argument("--seconds", type=int, default=60, help="rough length of the sketch (default 60)")
    ap.add_argument("--preview", action="store_true", help="quick 480p 30 fps render (default: 1080p 60 fps)")
    ap.add_argument("--format", choices=["landscape", "vertical"], default="landscape",
                    help="landscape 16:9 (default) or vertical 9:16 for Shorts")
    ap.add_argument("--write-only", action="store_true", help="only write script.json/.txt (to edit it), no video")
    ap.add_argument("--no-generate", action="store_true", help="never draw missing characters/things/backgrounds "
                    "with ComfyUI, use placeholders (default: draw them when ComfyUI runs)")
    ap.add_argument("--use-screenshots", action="store_true", help="use flow 6 screenshots (characters/out) for "
                    "characters without caricatures - those are the channel's own designs, not for publishing")
    ap.add_argument("--save-cast", action="store_true", help="save this sketch's characters (picture, personality, "
                    "look, voice) in comedy/library/characters.json; later sketches reuse them by name")
    ap.add_argument("--no-library", action="store_true", help="ignore the saved characters and backgrounds")
    ap.add_argument("--new-backgrounds", action="store_true", help="draw the backgrounds again instead of "
                    "reusing the saved ones of comedy/library/scenes (the new ones replace them)")
    ap.add_argument("--force-rerender", action="store_true", help="ignore cached scene renders and render every scene again")
    ap.add_argument("--rerender-scenes", default="", help="comma-separated 1-based scene numbers to force rerender (selective segment render)")
    ap.add_argument("--voice-engine", choices=["auto", "kokoro", "sapi", "hf", "breeze"], default="auto",
                    help="auto = Kokoro for English/Spanish/French/Italian/Portuguese/Hindi/Japanese/Chinese, else the "
                         "Windows voices; hf = a Hugging Face TTS checkpoint on the GPU (--tts-model), breeze = "
                         "Breeze TTS 2 voice design")
    ap.add_argument("--tts-model", default=None,
                    help="voice model for --voice-engine hf: audio8 (default, Audio8-TTS-Realistic-Air, 23 languages), "
                         "breeze, or any Hugging Face repo id of a transformers text-to-speech model")
    ap.add_argument("--music", choices=["auto", "calm", "funny", "none"], default="auto",
                    help="quiet music bed: auto = fits each scene (the script's per-scene mood: deadpan, bouncy, "
                    "tense, pompous, sad, sneaky, triumphant, none - default); calm/funny/none = one bed for the "
                    "whole sketch")
    ap.add_argument("--art", choices=["raster", "svg"], default="raster",
                    help="raster = bitmap drawings only, .svg files are ignored (default); svg = vector drawings: an "
                    ".svg next to a drawing is used, else it is traced once with vtracer and cached as <name>.svg "
                    "(sharp close-ups, slower render)")
    ap.add_argument("--limbs", action="store_true", help="animate the head separately from the body (it nods/bobs "
                    "while talking, instead of the whole cutout squashing as one piece) - split automatically at "
                    "the neck, no extra drawings needed")
    ap.add_argument("--no-subtitles", action="store_true")
    ap.add_argument("--no-end-card", action="store_true")
    ap.add_argument("--handle", default="", help="channel name shown top right, e.g. @mychannel")
    ap.add_argument("--brand-kit", type=Path, default=None, help="optional brand_kit.json for CI defaults (handle/outro/logo/colors)")
    ap.add_argument("--workers", type=int, default=max(1, min(6, (os.cpu_count() or 2) // 2)),
                    help="parallel render processes (default: half the CPU threads, max 6)")
    ap.add_argument("--seed", type=int, default=None)
    ap.add_argument("--out", type=Path, default=HERE / "out")
    args = ap.parse_args()
    if not args.topic and not args.script:
        ap.error("give --topic \"...\" or --script path\\to\\script.json")
    started = time.time()
    cast_names, cast_images = parse_cast(args.cast)
    personalities = {n.strip(): t.strip() for n, _, t in (p.partition("=") for p in args.personality)
                     if n.strip() and t.strip()}
    landscape = args.format == "landscape"
    use_library = not args.no_library

    # ---- 1. write
    if args.script:
        raw = json.loads(args.script.read_text(encoding="utf-8"))
        script = writer.normalize(raw)
        folder = args.script.resolve().parent
    else:
        print(f"[write  ] {llm.text_label()} writes the sketch ...")
        if not llm.available():
            sys.exit("No LLM available: set OPENROUTER_API_KEY in .env or start Ollama.")
        for attempt in range(3):
            try:
                hints = {**(library.personalities(cast_names) if use_library else {}), **personalities}
                script = writer.normalize(writer.write(args.topic, args.lang, args.seconds, cast_names, known_names(), llm,
                                                              hints, library.places(landscape) if use_library else ()))
                break
            except (ValueError, RuntimeError, KeyError, TypeError) as e:
                print(f"[write  ] unusable script ({str(e)[:150]}), trying again ...")
        else:
            sys.exit("The LLM did not write a usable script, try again or another --topic.")
        llm.unload()
        folder = args.out / f"{cast_mod.mc.slug(script['title'])[:60]}_{dt.date.today():%Y%m%d}"
    bind_images(script, cast_images)
    bind(script, personalities, "personality")
    script.setdefault("seed", args.seed if args.seed is not None else random.randint(0, 2**31))
    script["lang"] = args.lang if not args.script else raw.get("lang", args.lang)
    if use_library:
        library.fill(script["cast"], script["lang"])
    folder.mkdir(parents=True, exist_ok=True)
    print(writer.as_text(script))

    # ---- 3a. voices first: they don't need the GPU and fix the cast's voices in script.json
    voices = voice.Voices(script["lang"], args.voice_engine, args.tts_model)
    voices.assign(script["cast"], llm)
    tmp_script = folder / "script.json.tmp"  # never a half-written script.json, also when cancelled right now
    tmp_script.write_text(json.dumps(script, indent=2, ensure_ascii=False), encoding="utf-8")
    os.replace(tmp_script, folder / "script.json")
    (folder / "script.txt").write_text(writer.as_text(script), encoding="utf-8")
    print(f"[write  ] {folder / 'script.json'}")
    if args.save_cast:
        library.remember(script["cast"], script["lang"])
    if args.write_only:
        return 0

    # ---- 2. cast
    comfy = cast_mod.mc.reachable(cast_mod.mc.COMFY_URL)
    generate = comfy and not args.no_generate
    if not generate:
        print("[cast   ] " + ("drawing disabled" if args.no_generate else "ComfyUI is not running") +
              ": missing drawings become placeholders")
    cs = cast_mod.Cast(generate=generate, use_screenshots=args.use_screenshots, seed=script["seed"], art=args.art)
    if args.use_screenshots:
        print("[cast   ] note: flow-6 screenshots are the channel's own character designs - fine for testing, "
              "don't publish them")
    sprites = {}
    for m in script["cast"]:
        faces = {"neutral"} | {b.get("face") for sc in script["scenes"] for b in sc["beats"] if b.get("who") == m["name"]}
        faces |= {f for sc in script["scenes"] for b in sc["beats"] for n, f in (b.get("react") or {}).items() if n == m["name"]}
        faces |= {"shocked"} if any(b.get("target") == m["name"] for sc in script["scenes"] for b in sc["beats"]) else set()
        sprites[m["name"]] = cs.character(m, sorted(f for f in faces if f))
        # the thumbnail may also use expressive faces the sketch doesn't, but only ones already drawn
        for f, p in cast_mod.Cast(seed=script["seed"], art=args.art).character(m, render.THUMB_FACES).items():
            if p and cast_mod._variant_key(cast_mod.FACE_PROMPTS[f]) in Path(p).stem:
                sprites[m["name"]].setdefault(f, p)
    burned = {b.get("target") for sc in script["scenes"] for b in sc["beats"] if b.get("event") == "hit"} | \
             {b.get("thing") for sc in script["scenes"] for b in sc["beats"] if b.get("event") == "explode"}
    for thing in writer.things(script):
        sprites[thing] = cs.thing(thing, ["normal", "fire"] if thing in burned else ["normal"])
    W_, H_ = (16, 9) if landscape else (9, 16)
    bg_paths, reused = {}, set()
    for si, sc in enumerate(script["scenes"]):
        kind = sc["background"]
        saved = library.scene(kind, landscape) if use_library and not args.new_backgrounds else None
        if saved is not None:
            bg_paths[si] = saved
            reused.add(kind)
            continue
        path = scene_mod.ai_path(kind, W_, H_, script["seed"] + si)
        if path is not None and generate and (not path.exists() or args.new_backgrounds):
            path.unlink(missing_ok=True)
            try:
                scene_mod.generate(kind, W_, H_, script["seed"] + si, cast_mod.mc)
            except Exception as e:  # one failed drawing must not cost the whole sketch
                print(f"[scene  ] drawing {kind} failed ({str(e)[:150]}), using the plain set")
        bg_paths[si] = path if path is not None and path.exists() else None
        if bg_paths[si] is not None and use_library:
            bg_paths[si] = library.keep_scene(kind, landscape, bg_paths[si])
    if reused:
        print(f"[scene  ] saved background reused: {', '.join(sorted(reused))}")
    if args.art == "svg":
        sprites = {k: {s: cast_mod.vector(p) if p else None for s, p in v.items()} for k, v in sprites.items()}
        bg_paths = {k: cast_mod.vector(p, "photo") if p else None for k, p in bg_paths.items()}
    for name, states in sprites.items():
        missing = [s for s, p in states.items() if p is None]
        if missing:
            print(f"[cast   ] {name}: placeholder for {', '.join(missing)}")

    # ---- 3b + 4. voices and timeline
    short, fps, preset, crf = QUALITY["preview" if args.preview else "final"]
    W, H = (round(short * 16 / 9 / 2) * 2, short) if args.format == "landscape" else (short, round(short * 16 / 9 / 2) * 2)
    brand_kit = {}
    if args.brand_kit and Path(args.brand_kit).exists():
        try:
            brand_kit = json.loads(Path(args.brand_kit).read_text(encoding="utf-8"))
            print(f"[brand  ] loaded {args.brand_kit}")
        except Exception as e:
            print(f"[brand  ] could not read brand kit: {e}")
    handle = args.handle or brand_kit.get("handle", "") or brand_kit.get("name", "")
    print(f"[voice  ] {voices.label()} speaks {sum('say' in b for sc in script['scenes'] for b in sc['beats'])} lines ...")
    plan, dialogue, effects = timeline.build(
        script, {k: {s: (str(p) if p else None) for s, p in v.items()} for k, v in sprites.items()},
        voices.say, W, H, fps, end_card=not args.no_end_card, subtitles=not args.no_subtitles,
        handle=handle, seed=script["seed"], bg_paths={k: (str(v) if v else None) for k, v in bg_paths.items()},
        brand_kit=brand_kit)
    plan["rig"] = args.limbs
    voices.unload()  # a GPU voice model must not keep the VRAM the renderers and ComfyUI need
    print(f"[plan   ] {plan['total']:.1f} s, {len(plan['scenes'])} scenes, {W}x{H} @ {fps} fps")

    # ---- 5. sound
    quality = "preview" if args.preview else "final"
    tmp = folder / f"_tmp_{quality}"
    tmp.mkdir(parents=True, exist_ok=True)
    wav = sound.mix(tmp / "audio.wav", plan["total"], dialogue, effects, args.music, script["seed"], plan["scenes"])

    # ---- 6. render
    name = cast_mod.mc.slug(script["title"])[:60] + ("_preview" if args.preview else "")
    print(f"[render ] {args.workers} workers ...")
    rerender_scenes = set()
    for part in str(getattr(args, "rerender_scenes", "") or "").replace(";", ",").split(","):
        part = part.strip()
        if not part: continue
        if "-" in part:
            a,b = part.split("-",1)
            try: rerender_scenes.update(range(int(a)-1, int(b)))
            except Exception: pass
        else:
            try: rerender_scenes.add(int(part)-1)
            except Exception: pass
    video = render.encode(plan, args.workers, preset, crf, tmp, folder / "_render" / quality, force=args.force_rerender, rerender_scenes=sorted(rerender_scenes))
    thumb = render.thumbnail(plan, folder / f"{name}_thumbnail.jpg")
    out = folder / f"{name}.mp4"
    render.top5.mux(video, out, cover=thumb, audio=wav)
    shutil.rmtree(tmp, ignore_errors=True)
    project = {
        "version": 1,
        "title": script.get("title"),
        "script": str(folder / "script.json"),
        "output": str(out),
        "thumbnail": str(thumb),
        "quality": quality,
        "force_rerender": bool(args.force_rerender),
        "render_changed_only": not bool(args.force_rerender),
        "created_at": time.time(),
        "cast": script.get("cast", []),
        "scenes": [
            {
                "i": i,
                "kind": sc.get("kind"),
                "label": sc.get("label"),
                "mood": sc.get("mood"),
                "t0": sc.get("t0"),
                "t1": sc.get("t1"),
                "beats": len(sc.get("beats", [])),
            }
            for i, sc in enumerate(script.get("scenes", []))
        ],
    }
    (folder / "project.json").write_text(json.dumps(project, indent=2, ensure_ascii=False), encoding="utf-8")
    print(f"[done   ] {out}  ({plan['total']:.0f} s video in {(time.time() - started) / 60:.1f} min)")
    if args.preview:
        print(f"[done   ] happy with it? Edit {folder / 'script.json'} if needed, then render it in 1080p 60 fps:\n"
              f"          12-comedy.bat --script \"{folder / 'script.json'}\"")
    return 0


if __name__ == "__main__":
    sys.exit(main())

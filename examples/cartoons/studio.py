"""One-command video pipeline for the cartoon studio.

Idea in, finished short out. The workflow the studio built up over the last
cartoons is encoded here so every future video gets it by default:

    python studio.py new "A llama who runs the office coffee machine" \
        --title "The Llama Barista" --characters "Bella: tiny office worker, blue hoodie" --portrait
    # -> cartoon_22.py, a ready-to-render skeleton with placeholders
    #    (60 fps, acting, poses, gestures, emotion-tagged dialogue, SFX cues)

    python studio.py check   cartoon_22.py        # static checks on the script
    python studio.py prepare cartoon_22.py        # speak the lines, write the acting manifest
    python studio.py stills  cartoon_22.py 2.0,15.5   # visual check renders -> _check/
    python studio.py render  cartoon_22.py        # 60 fps, portrait or landscape
    python studio.py mix     cartoon_22.py        # voices + intonation + scene music + SFX
    python studio.py make    cartoon_22.py        # prepare -> render -> mix -> verify
    python studio.py verify  cartoon_22.py        # ffprobe the mp4: fps, size, duration, audio

`new` numbers the file after the highest existing cartoon_NN.py, fills in the
title, idea and cast notes, and prints the path. Writing the actual scenes is
the creative part: everything mechanical (fonts, frame sizes, 60 fps, speech
caching, audio mixing, font fallbacks) is already wired in the skeleton.
"""

from __future__ import annotations

import argparse
import importlib.util
import json
import math
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
EMBEDDED_PY = r"C:\dev\local-llm\ComfyUI_windows_portable\python_embeded\python.exe"
DEFAULT_FPS = "60"
LANDSCAPE = ("1920", "1080")
PORTRAIT = ("1080", "1920")


def _py() -> str:
    """The interpreter that runs the studio scripts (embedded Python if available)."""
    return EMBEDDED_PY if Path(EMBEDDED_PY).exists() else sys.executable


def _strip_comments(src: str) -> str:
    return re.sub(r"#.*", "", src)


def _next_number() -> int:
    nums = [int(m.group(1)) for p in HERE.glob("cartoon_*.py") if (m := re.search(r"cartoon_(\d+)\.py$", p.name))]
    return (max(nums) + 1) if nums else 1


def _load_cartoon(path: Path):
    sys.path.insert(0, str(HERE))
    spec = importlib.util.spec_from_file_location(path.stem, str(path))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def _run(cmd: list[str], env: dict | None = None, check: bool = True) -> int:
    e = dict(os.environ)
    if env:
        e.update(env)
    print("  $", " ".join(cmd), flush=True)
    return subprocess.run(cmd, cwd=str(HERE), env=e, check=check).returncode


# ---------------------------------------------------------------- template
SKELETON = '''"""{title}: {idea}

{eight}_second cartoon, written as a cartoon script for the studio pipeline:
{shape} output, {fps} fps, flat thick-outlined freeonis look, expressive faces that
are driven by the spoken lines (acting.py), poses blended with poses(),
emotion-tagged conversational dialogue (emotion tags below), music by scene
mood, and action-matched SFX cues.

Characters: {cast_note}
"""

import math

from acting import Acting
from cartoon_lib import H, W, clamp01, ease, lerp, mix, pop
from freeonis_lib import (
    BLUE, CREAM, GREEN, INK, ORANGE, PINK, PURPLE, RED, SKY, YELLOW,
    Humanoid, card, face, impact_text, lower_third, poses, shock_marks,
    speed_lines, subtitle, sweat, wall_bg,
)

TITLE = "{title}"

# ---- CAST ----------------------------------------------------------------
# Predefined characters: {chars}
# Give every character a distinct look (skin, shirt, hair colour, hair_style,
# hat, beard, size r) and a distinct voice. 3+ visibly different people.
HERO = Humanoid(shirt=BLUE, hair="#241a12", hair_style="spiky", pants="#333", r=50)
SIDEKICK = Humanoid(skin="#c98f6b", shirt=GREEN, hair="#5b3a29", hair_style="bun", pants="#2f3b52", r=46, hat="beanie")
RIVAL = Humanoid(skin="#e8b98a", shirt=PINK, hair="#c9c9c9", hair_style="bald", pants="#444", r=56, glasses=True, beard=True)

# Voice per character (kokoro:<voice>, supertonic:<style>, sapi:<Windows voice>).
HERO_V = "kokoro:am_puck"
SIDEKICK_V = "kokoro:af_sky"
RIVAL_V = "supertonic:M3"

# Acting reads _speech/<file>/lines.json (written by `studio.py prepare`), so
# ACT.face(t, VOICE) gives lip-sync + the mood of the line being spoken to
# whoever is talking, and reactions to whoever is listening.
ACT = Acting(__file__)

FLOOR = H * 0.82
HERO_X = W * 0.30
SIDE_X = W * 0.70


# ---- SETS ----------------------------------------------------------------
def room(p, t=0.0, tone="#fdf1dc"):
    wall_bg(p, t=t, color=tone)


# ---- SCENES --------------------------------------------------------------
# (seconds, draw fn(p, t, dur)). Total must be exactly 60.0 (cartoon_lib.SECONDS).
# Write 5-9 scenes with varied staging, closeups, cuts and a clear ending.
def s0(p, t, dur):
    card(p, "{title}", "{idea_short}", t)


def s1(p, t, dur):
    room(p, t)
    HERO.draw(p, HERO_X, FLOOR, t, **ACT.face(t, HERO_V),
              **poses(t, [(0.0, {{"lean": 0.0, "arm_r": 0.0}}), (1.0, {{"lean": 0.12, "arm_r": 0.9}})]))
    SIDEKICK.draw(p, SIDE_X, FLOOR, t, **ACT.face(t, SIDEKICK_V), look=(-0.5, 0))
    subtitle(p, "{title} - opening line goes here.", t, 0.8, 5.5)
    subtitle(p, "And the answer comes here.", t, 6.2, 11.0)


def s2(p, t, dur):
    room(p, t, tone="#dff2e4")
    RIVAL.draw(p, W * 0.5, FLOOR, t, **ACT.face(t, RIVAL_V))
    HERO.draw(p, HERO_X, FLOOR, t, **ACT.face(t, HERO_V), look=(0.5, 0))
    SIDEKICK.draw(p, SIDE_X, FLOOR, t, **ACT.face(t, SIDEKICK_V), look=(-0.5, 0))
    subtitle(p, "Then the twist lands here...", t, 0.8, 5.5)
    subtitle(p, "And the last line wraps it up.", t, 6.2, 12.5)
    if t > 12.5:
        impact_text(p, "THE END", W / 2, H * 0.22, t - 12.5, color=YELLOW)


SCENES = [
    (4.0, s0), (28.0, s1), (28.0, s2),
]

# ---- SFX -----------------------------------------------------------------
# (global seconds, kind) - sparse one-shots that match what happens on screen
# (a fall, a door, a pop, footsteps, the punchline hit). Kinds:
# impact, thud, whoosh, pop, ding, coin, magic, footstep, door, laser, powerup,
# glitch, warp. Example: SFX = [(4.1, "footstep"), (9.6, "pop"), (42.0, "whoosh")]
SFX = [
    (55.0, "ding"),
]

# ---- DIALOGUE --------------------------------------------------------------
# (global seconds, "line", voice[, speed][, emotion])
# - global seconds = scene start + the subtitle window start in that scene
# - longer, conversational lines with punctuation: clauses are intoned from
#   punctuation (, . ? ! ...) automatically - questions rise, exclamations lift
# - emotions: neutral, happy, excited, curious, nervous, shock, angry, smug,
#   deadpan, sad, whisper
# LINES = [(5.0, "First line...", HERO_V, "curious"), ...]
LINES = []

if __name__ == "__main__":
    from cartoon_lib import render

    render(__import__("sys").modules[__name__])
'''


def _slug(title: str) -> str:
    return re.sub(r"[^a-z0-9]+", "-", title.lower()).strip("-")


def cmd_new(args) -> Path:
    num = args.number or _next_number()
    if (HERE / f"cartoon_{num}.py").exists() and not args.force:
        raise SystemExit(f"cartoon_{num}.py already exists (use --number or --force)")
    title = args.title or (args.idea[:40].strip().rstrip(".") + ("..." if len(args.idea) > 40 else ""))
    idea = args.idea.strip()
    idea_short = idea if len(idea) <= 44 else idea[:41].rstrip() + "..."
    chars = [c.strip() for c in (args.characters or "").split(";") if c.strip()]
    cast_note = "; ".join(chars) if chars else "invent 3+ distinct characters that fit the idea"
    shape = "portrait 1080x1920" if args.portrait else "landscape 1920x1080"
    src = SKELETON.format(
        title=title, idea=idea, eight="60", shape=shape, fps=DEFAULT_FPS,
        cast_note=cast_note, chars=", ".join(chars) or "none given - invent them", idea_short=idea_short,
    )
    # the skeleton has doubled braces only where .format needs literal ones - none left, keep it simple
    out = HERE / f"cartoon_{num}.py"
    out.write_text(src, encoding="utf-8", newline="\n")
    print(f"wrote {out}")
    print("next: fill in the cast, scenes, dialogue and SFX; then")
    print(f"  python studio.py check   {out.name}")
    print(f"  python studio.py prepare {out.name}")
    print(f"  python studio.py stills  {out.name} 2.0,10.0" + (" --portrait" if args.portrait else ""))
    print(f"  python studio.py make    {out.name}" + (" --portrait" if args.portrait else ""))
    return out


# ---------------------------------------------------------------- commands
def cmd_check(path: Path) -> bool:
    mod = _load_cartoon(path)
    ok = True
    total = sum(d for d, _ in getattr(mod, "SCENES", []))
    if not math.isclose(total, 60.0, abs_tol=0.01):
        print(f"  scenes total {total:.2f}s - must be 60.0s")
        ok = False
    if not hasattr(mod, "ACT"):
        print("  warning: no ACT = Acting(__file__) - faces will not act from speech")

    from cartoon_audio import EMOTIONS, SFX_KINDS, parse_voice

    lines = getattr(mod, "LINES", [])
    for i, line in enumerate(lines):
        if len(line) < 3:
            print(f"  line {i}: {line!r} needs (seconds, text, voice)")
            ok = False
            continue
        at, text, voice = line[0], line[1], line[2]
        if not re.match(r"^(kokoro|supertonic|sapi):", str(voice)):
            print(f"  line {i} ({at}s): voice {voice!r} should be engine:name")
            ok = False
        emo = line[4] if len(line) >= 5 else (line[3] if len(line) == 4 and isinstance(line[3], str) and line[3] in EMOTIONS else None)
        if emo is not None and not isinstance(emo, dict) and emo not in EMOTIONS:
            print(f"  line {i} ({at}s): unknown emotion {emo!r} (known: {', '.join(sorted(EMOTIONS))})")
            ok = False
        if not (0 <= at < total):
            print(f"  line {i}: starts at {at}s, outside 0..{total:.0f}s")
            ok = False

    for at, kind in getattr(mod, "SFX", []):
        if kind not in SFX_KINDS:
            print(f"  SFX {at}s: unknown kind {kind!r} (known: {', '.join(sorted(SFX_KINDS))})")
            ok = False

    script = path.read_text(encoding="utf-8")
    n_cast = len(re.findall(r"=\s*Humanoid\(", script))
    if n_cast < 3:
        print(f"  cast: only {n_cast} distinct Humanoid(...) presets - add more variety")
    ext = path.with_suffix(".mp4")
    if ext.exists():
        info = _probe(ext)
        print(f"  mp4: {info.get('width')}x{info.get('height')} @ {info.get('fps')} fps, {info.get('duration')}s, audio={'yes' if info.get('audio') else 'no'}")
    else:
        print("  mp4: not rendered yet")
    manifest = HERE / "_speech" / path.stem / "lines.json"
    print(f"  lines: {len(lines)}, sfx cues: {len(getattr(mod, 'SFX', []))}, cast presets: {n_cast}, acting manifest: {'yes' if manifest.exists() else 'no (run prepare)'}")
    return ok


def _ffprobe() -> str:
    return shutil.which("ffprobe") or r"C:\dev\tools\ffmpeg\bin\ffprobe.exe"


def _probe(mp4: Path) -> dict:
    try:
        out = subprocess.run(
            [_ffprobe(), "-v", "error", "-show_entries", "stream=codec_type,width,height,r_frame_rate:format=duration",
             "-of", "json", str(mp4)], capture_output=True, text=True, check=True).stdout
        data = json.loads(out)
    except Exception:
        return {}
    info = {"duration": round(float(data.get("format", {}).get("duration", 0)), 2)}
    for st in data.get("streams", []):
        if st.get("codec_type") == "video":
            num, den = st.get("r_frame_rate", "0/1").split("/")
            info.update(width=st.get("width"), height=st.get("height"), fps=round(float(num) / max(1.0, float(den)), 2))
        elif st.get("codec_type") == "audio":
            info["audio"] = True
    return info


def cmd_prepare(path: Path) -> bool:
    r = subprocess.run([_py(), "cartoon_audio.py", path.name, "--prepare"], cwd=str(HERE), capture_output=True, text=True)
    sys.stdout.write(r.stdout)
    sys.stderr.write(r.stderr)
    overlaps = [ln for ln in (r.stdout + r.stderr).splitlines() if "overlap" in ln.lower()]
    if r.returncode != 0:
        return False
    if overlaps:
        print("\nOVERLAPS - shorten the earlier line or move the next line later, then re-run prepare:")
        for o in overlaps:
            print("  " + o)
        return False
    return True


def _render_env(portrait: bool, fps: str) -> dict:
    w, h = PORTRAIT if portrait else LANDSCAPE
    return {"CARTOON_W": w, "CARTOON_H": h, "CARTOON_FPS": fps}


def cmd_stills(path: Path, moments: str, portrait: bool) -> bool:
    w, h = ("540", "960") if portrait else ("960", "540")
    r = subprocess.run([_py(), "_stills.py", path.name, moments], cwd=str(HERE), env={**os.environ, "CARTOON_W": w, "CARTOON_H": h})
    return r.returncode == 0


def cmd_render(path: Path, portrait: bool, fps: str) -> bool:
    env = _render_env(portrait, fps)
    print(f"  rendering {path.name} at {env['CARTOON_W']}x{env['CARTOON_H']} @ {fps} fps", flush=True)
    r = subprocess.run(
        [_py(), "-c", "import sys; sys.path.insert(0, '.'); import cartoon_lib; cartoon_lib.main()", path.name],
        cwd=str(HERE), env={**os.environ, **env})
    return r.returncode == 0


def cmd_mix(path: Path) -> bool:
    r = subprocess.run([_py(), "cartoon_audio.py", path.name], cwd=str(HERE))
    return r.returncode == 0


def cmd_verify(path: Path) -> bool:
    mp4 = path.with_suffix(".mp4")
    if not mp4.exists():
        print(f"  {mp4.name} is missing")
        return False
    info = _probe(mp4)
    ok = bool(info) and info.get("fps", 0) >= 59.0 and bool(info.get("audio")) and abs(info.get("duration", 0) - 60.0) < 0.6
    print(f"  {mp4.name}: {info.get('width')}x{info.get('height')} @ {info.get('fps')} fps, {info.get('duration')}s, audio={'yes' if info.get('audio') else 'no'} -> {'OK' if ok else 'CHECK'}")
    return ok


def cmd_make(path: Path, portrait: bool, fps: str) -> bool:
    print(f"[{path.stem}] prepare")
    if not cmd_prepare(path):
        return False
    print(f"[{path.stem}] render")
    if not cmd_render(path, portrait, fps):
        return False
    print(f"[{path.stem}] mix")
    if not cmd_mix(path):
        return False
    print(f"[{path.stem}] verify")
    return cmd_verify(path)


def cmd_list() -> None:
    for p in sorted(HERE.glob("cartoon_*.py")):
        if not re.match(r"cartoon_\d+\.py$", p.name):
            continue
        mp4 = p.with_suffix(".mp4")
        info = _probe(mp4) if mp4.exists() else {}
        state = f"{info.get('fps', '?')} fps, {info.get('duration', '?')}s, audio={'y' if info.get('audio') else 'n'}" if info else "not rendered"
        print(f"{p.name:16} {state}")


def main() -> None:
    ap = argparse.ArgumentParser(description="Idea -> finished cartoon pipeline")
    sub = ap.add_subparsers(dest="cmd", required=True)

    n = sub.add_parser("new", help="write a new numbered cartoon skeleton from a rough idea")
    n.add_argument("idea")
    n.add_argument("--title")
    n.add_argument("--characters", help="predefined cast: 'Name: look; Name: look'")
    n.add_argument("--portrait", action="store_true", help="vertical short 1080x1920")
    n.add_argument("--number", type=int)
    n.add_argument("--force", action="store_true")

    for name in ("check", "prepare", "mix", "verify"):
        c = sub.add_parser(name)
        c.add_argument("cartoon")

    for name in ("render", "make"):
        c = sub.add_parser(name)
        c.add_argument("cartoon")
        c.add_argument("--portrait", action="store_true")
        c.add_argument("--landscape", action="store_true")
        c.add_argument("--fps", default=DEFAULT_FPS)

    s = sub.add_parser("stills")
    s.add_argument("cartoon")
    s.add_argument("moments")
    s.add_argument("--portrait", action="store_true")

    sub.add_parser("list")

    a = ap.parse_args()
    if a.cmd == "new":
        cmd_new(a)
    elif a.cmd == "list":
        cmd_list()
    else:
        path = (HERE / a.cartoon).resolve() if not Path(a.cartoon).is_absolute() else Path(a.cartoon)
        portrait = bool(getattr(a, "portrait", False))
        if a.cmd == "check":
            ok = cmd_check(path)
            raise SystemExit(0 if ok else 1)
        if a.cmd == "prepare":
            raise SystemExit(0 if cmd_prepare(path) else 1)
        if a.cmd == "stills":
            raise SystemExit(0 if cmd_stills(path, a.moments, portrait) else 1)
        if a.cmd == "render":
            raise SystemExit(0 if cmd_render(path, portrait, a.fps) else 1)
        if a.cmd == "mix":
            raise SystemExit(0 if cmd_mix(path) else 1)
        if a.cmd == "verify":
            raise SystemExit(0 if cmd_verify(path) else 1)
        if a.cmd == "make":
            raise SystemExit(0 if cmd_make(path, portrait, a.fps) else 1)


if __name__ == "__main__":
    main()

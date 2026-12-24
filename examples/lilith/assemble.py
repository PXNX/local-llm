"""Assemble the Lilith short film into lilith.mp4 (120 s, 1280x720 @ 30 fps).

The three parts share the 120 s timeline of lilith_audio.py:

    0.0 -   7.0 s   Three.js title      examples/lilith/_frames_web/intro/####.png (210 frames)
    7.0 - 113.0 s   Blender film        examples/lilith/_frames/f_####.png (frames 1..3180)
    113.0 - 120.0 s Three.js outro      examples/lilith/_frames_web/outro/####.png (210 frames)

How the frames are produced (run from examples/lilith):

    C:\\dev\\tools\\blender-4.5.18-windows-x64\\blender.exe -b --factory-startup -P lilith_film.py -- --frames _frames
    ComfyUI_windows_portable\\python_embeded\\python.exe lilith_audio.py
    cd web
    node capture.mjs --shot intro --out ../_frames_web
    node capture.mjs --shot outro --out ../_frames_web

Then:

    python assemble.py            # build lilith.mp4 and verify streams
    python assemble.py --stills   # also extract check stills to _check/
"""

from __future__ import annotations

import json
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
FPS = 30
TOTAL = 120.0
INTRO_FRAMES = 210
FILM_FRAMES = 3180  # Blender renders 3181 (both 7.0 s and 113.0 s); the last one belongs to the outro's first frame
OUTRO_FRAMES = 210
FFMPEG = shutil.which("ffmpeg") or r"C:\dev\tools\ffmpeg\bin\ffmpeg.exe"
FFPROBE = shutil.which("ffprobe") or r"C:\dev\tools\ffmpeg\bin\ffprobe.exe"


def run(cmd: list[str], **kw):
    print("+", " ".join(str(c) for c in cmd[:6]), "..." if len(cmd) > 6 else "")
    return subprocess.run(cmd, check=True, **kw)


def verify(mp4: Path) -> dict:
    out = subprocess.run(
        [FFPROBE, "-v", "error", "-show_entries",
         "format=duration,size:stream=index,codec_type,codec_name,width,height,r_frame_rate,avg_frame_rate,nb_frames,pix_fmt,sample_rate,channels",
         "-of", "json", str(mp4)],
        check=True, capture_output=True, text=True,
    ).stdout
    info = json.loads(out)
    v = next(s for s in info["streams"] if s["codec_type"] == "video")
    a = next((s for s in info["streams"] if s["codec_type"] == "audio"), None)
    dur = float(info["format"]["duration"])
    num, den = v["avg_frame_rate"].split("/")
    fps = float(num) / float(den)
    frames = int(v.get("nb_frames", 0))
    ok = (
        abs(dur - TOTAL) < 0.06
        and abs(fps - FPS) < 0.01
        and frames == INTRO_FRAMES + FILM_FRAMES + OUTRO_FRAMES
        and v["width"] == 1280 and v["height"] == 720
        and a is not None and a["codec_name"] == "aac"
    )
    size_mb = int(info["format"]["size"]) / 1e6
    print(f"  {mp4.name}: {v['width']}x{v['height']} @ {fps:.3f} fps, {frames} frames, {dur:.2f}s, "
          f"video={v['codec_name']}/{v.get('pix_fmt')}, audio={a['codec_name'] if a else 'none'}, {size_mb:.1f} MB -> {'OK' if ok else 'CHECK'}")
    return {"ok": ok, "duration": dur, "fps": fps, "frames": frames}


def main() -> int:
    intro_dir = HERE / "_frames_web" / "intro"
    outro_dir = HERE / "_frames_web" / "outro"
    film_dir = HERE / "_frames"
    wav = HERE / "lilith_audio.wav"
    mp4 = HERE / "lilith.mp4"

    missing = []
    for d, n, pat in ((intro_dir, INTRO_FRAMES, "{:04d}.png"), (outro_dir, OUTRO_FRAMES, "{:04d}.png")):
        have = sum(1 for i in range(n) if (d / pat.format(i)).exists())
        if have != n:
            missing.append(f"{d}: {have}/{n} frames")
    film_have = sum(1 for i in range(1, FILM_FRAMES + 1) if (film_dir / f"f_{i:04d}.png").exists())
    if film_have != FILM_FRAMES:
        missing.append(f"{film_dir}: {film_have}/{FILM_FRAMES} frames")
    if not wav.exists():
        missing.append(f"{wav} (run lilith_audio.py)")
    if missing:
        print("missing inputs:\n  " + "\n  ".join(missing))
        return 1

    filter_complex = (
        f"[0:v]fps={FPS},format=yuv420p,setsar=1[v0];"
        f"[1:v]fps={FPS},trim=end_frame={FILM_FRAMES},setpts=PTS-STARTPTS,format=yuv420p,setsar=1[v1];"
        f"[2:v]fps={FPS},format=yuv420p,setsar=1[v2];"
        f"[v0][v1][v2]concat=n=3:v=1:a=0[v]"
    )
    cmd = [
        FFMPEG, "-y", "-hide_banner", "-loglevel", "warning",
        "-framerate", str(FPS), "-start_number", "0", "-i", str(intro_dir / "%04d.png"),
        "-framerate", str(FPS), "-start_number", "1", "-i", str(film_dir / "f_%04d.png"),
        "-framerate", str(FPS), "-start_number", "0", "-i", str(outro_dir / "%04d.png"),
        "-i", str(wav),
        "-filter_complex", filter_complex,
        "-map", "[v]", "-map", "3:a",
        "-c:v", "libx264", "-preset", "slow", "-crf", "17", "-profile:v", "high", "-level", "4.1", "-pix_fmt", "yuv420p",
        "-r", str(FPS), "-g", "60", "-bf", "2",
        "-color_primaries", "bt709", "-color_trc", "bt709", "-colorspace", "bt709", "-movflags", "+faststart",
        "-c:a", "aac", "-b:a", "192k", "-ar", "44100", "-ac", "2",
        "-t", str(TOTAL), str(mp4),
    ]
    run(cmd)
    report = verify(mp4)

    if "--stills" in sys.argv:
        out = HERE / "_check"
        out.mkdir(exist_ok=True)
        for t in (0.6, 2.6, 4.6, 6.7, 7.3, 20.5, 35.0, 56.5, 80.0, 100.0, 112.6, 113.6, 116.0, 118.5, 119.8):
            f = out / f"film_{t:05.1f}.png"
            subprocess.run([FFMPEG, "-y", "-hide_banner", "-loglevel", "error", "-ss", f"{t:.2f}", "-i", str(mp4),
                            "-frames:v", "1", str(f)], check=True)
        print(f"  stills -> {out}")
    return 0 if report["ok"] else 2


if __name__ == "__main__":
    raise SystemExit(main())

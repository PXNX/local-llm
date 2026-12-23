"""Acting from the spoken lines.

A cartoon can import `Acting` and let the actual speech drive its faces:

    ACT = Acting(__file__)

    def s1(p, t, dur):
        MILA.draw(p, x, y, t, **ACT.face(t, MILA_V))

It reads `_speech/<cartoon>/lines.json`, written by
`python cartoon_audio.py <cartoon>.py --prepare` (a normal mix run writes it
too), which lists every line with its start, length, voice, emotion and wav.

- `talk(t, voice)` is the mouth openness right now, straight from that line's
  loudness envelope - so the mouth closes on pauses and opens on stressed words.
- `mood(t, voice)` is the expression: the emotion of the line being spoken,
  a reaction while someone else speaks, or idle in the gaps.

Without a manifest nothing speaks: `talk` stays 0 and `mood` idle, so a
cartoon still renders before its audio was prepared.
"""

from __future__ import annotations

import json
import math
import wave
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
SPEECH = HERE / "_speech"
ENV_HZ = 60  # loudness samples per second, plenty for a mouth

# The renderer calls set_scene_start before each scene, so the times a scene
# passes in (local to it) can be matched against the global line times.
_SCENE_START = [0.0]


def set_scene_start(t: float):
    _SCENE_START[0] = t

# Emotion tag of the spoken line -> the face mood it plays with.
MOOD = {
    "happy": "happy", "excited": "happy", "curious": "listening",
    "smug": "smug", "deadpan": "deadpan",
    "sad": "sad", "whisper": "sad",
    "angry": "angry", "shock": "shock", "nervous": "panic",
}

# Emotion of the line someone is hearing -> how the listener reacts.
REACT = {
    "angry": "worried", "shock": "shock", "sad": "sad", "happy": "happy",
    "excited": "happy", "smug": "deadpan", "deadpan": "idle",
    "nervous": "listening", "curious": "listening", "whisper": "listening",
}


def _read_wav(path: Path) -> tuple[np.ndarray, int]:
    with wave.open(str(path), "rb") as w:
        sr, ch = w.getframerate(), w.getnchannels()
        raw = w.readframes(w.getnframes())
    x = np.frombuffer(raw, dtype=np.int16).astype(np.float32) / 32768.0
    if ch > 1:
        x = x.reshape(-1, ch).mean(axis=1)
    return x, sr


def _envelope(x: np.ndarray, sr: int) -> np.ndarray:
    """Loudness at ENV_HZ, 0..1, normalized per line."""
    win = max(1, int(sr / ENV_HZ))
    n = len(x) // win
    if n == 0:
        return np.zeros(1, dtype=np.float32)
    e = np.abs(x[: n * win]).reshape(n, win).mean(axis=1)
    # light smoothing so the mouth moves in shapes, not jitter
    kern = np.array([1, 2, 3, 2, 1], dtype=np.float32)
    kern /= kern.sum()
    e = np.convolve(e, kern, mode="same")
    top = float(np.percentile(e, 96)) if len(e) else 1.0
    return np.clip(e / max(1e-6, top), 0.0, 1.0).astype(np.float32) ** 0.6


class Acting:
    """The spoken lines of one cartoon, ready to drive faces."""

    def __init__(self, script: str | Path):
        self.lines: list[dict] = []
        manifest = SPEECH / Path(script).stem / "lines.json"
        if manifest.exists():
            data = json.loads(manifest.read_text(encoding="utf8"))
            for item in data.get("lines", []):
                wav = HERE / item["wav"]
                if not wav.exists():
                    continue
                x, sr = _read_wav(wav)
                self.lines.append({**item, "env": _envelope(x, sr)})
        self.lines.sort(key=lambda line: line["t"])

    def _line_at(self, t: float, voice: str | None = None) -> dict | None:
        for line in self.lines:
            if voice and line.get("voice") != voice:
                continue
            if line["t"] - 0.04 <= t < line["t"] + line["dur"]:
                return line
        return None

    def talk(self, t: float, voice: str | None = None) -> float:
        """Mouth openness 0..1 from the audio playing right now."""
        tg = t + _SCENE_START[0]
        line = self._line_at(tg, voice)
        if line is None:
            return 0.0
        i = int((tg - line["t"]) * ENV_HZ)
        return float(line["env"][i]) if 0 <= i < len(line["env"]) else 0.0

    def mood(self, t: float, voice: str | None = None) -> str:
        """The expression to wear: speaking emotion, a reaction, or idle."""
        tg = t + _SCENE_START[0]
        line = self._line_at(tg, voice)
        if line is not None:
            return MOOD.get(line.get("emotion") or "", "idle")
        other = self._line_at(tg)
        if other is not None:
            return REACT.get(other.get("emotion") or "", "listening")
        return "idle"

    def face(self, t: float, voice: str | None = None) -> dict:
        """Ready-made kwargs for face()/Humanoid.draw()/prop faces."""
        return {"mood": self.mood(t, voice), "talk": self.talk(t, voice), "sync": True}

    def beat(self, t: float, voice: str | None = None) -> float:
        """0..1 progress through the current line (0 in the gaps)."""
        tg = t + _SCENE_START[0]
        line = self._line_at(tg, voice)
        if line is None or line["dur"] <= 0:
            return 0.0
        return max(0.0, min(1.0, (tg - line["t"]) / line["dur"]))

"""Speech and music for the cartoons.

A cartoon module can declare dialogue, timed to its bubbles:

    LINES = [(start_seconds, "text", "voice"), ...]

with an optional 4th item = speaking speed and an optional emotion tag (or dict)
after it, e.g. `(3.2, "And you're 400 calories over.", "supertonic:M2", 1.0, "smug")`.
Emotions are listed in EMOTIONS: they bend the speed before synthesis and shape
the result (pitch, gain, tremolo, a breath) afterwards, so every engine can act.
A voice is either a bare Kokoro key (`af_heart`) or `engine:name`:

- kokoro:<voice>      Kokoro-82M ONNX (models/kokoro) - 50+ voices, the language
                      follows the voice prefix (a/b English US/UK, e Spanish,
                      f French, i Italian, j Japanese, p Portuguese, h Hindi,
                      z Chinese)
- sapi:<voice name>   the Windows voices (Microsoft David Desktop, Zira Desktop,
                      Hedda Desktop ...)
- supertonic:<style>  Supertonic 3 ONNX (models/supertonic) - M1-M5, F1-F5,
                      32 languages

CAST_OVERRIDES recasts a cartoon's authored voices across these engines, so the
same script can draw on several models at once.

The music follows the scenes: each scene takes a mood from the emotion tags of
its lines, and the tune changes mode, tempo and instruments with it, while
intro/outro jingles and scene-change hits come from the free CC0 packs that
`assets.py` downloads into `_assets/kenney/`.

`python cartoon_audio.py cartoon_01.py` speaks the lines, composes a tune, mixes
speech over ducked music and replaces the audio track of the rendered mp4.
"""

from __future__ import annotations

import hashlib
import importlib.util
import json
import math
import os
import random
import re
import shutil
import subprocess
import sys
import wave
from pathlib import Path

import numpy as np

SR = 44100
MODELS = Path("C:/dev/local-llm/models")
KOKORO_DIR = MODELS / "kokoro"
SUPERTONIC_DIR = MODELS / "supertonic"
HERE = Path(__file__).resolve().parent
SPEECH_DIR = HERE / "_speech"
ASSETS = HERE / "_assets" / "kenney"  # downloaded CC0 sounds (assets.py)

# Kokoro voice prefix -> phoneme language (same table as the comedy flow).
VOICE_LANG = {"a": "en-us", "b": "en-gb", "e": "es", "f": "fr-fr", "h": "hi", "i": "it", "j": "ja", "p": "pt-br", "z": "cmn"}

# Recast authored Kokoro voices onto other engines, per cartoon.
CAST_OVERRIDES = {
    "cartoon_01": {"am_onyx": "sapi:Microsoft David Desktop", "am_puck": "supertonic:M1"},
    "cartoon_02": {"af_sky": "supertonic:F1", "am_onyx": "sapi:Microsoft David Desktop"},
    "cartoon_03": {"am_puck": "supertonic:M3"},
    "cartoon_04": {
        "am_puck": "supertonic:M2",
        "af_bella": "sapi:Microsoft Hedda Desktop",
        "am_onyx": "sapi:Microsoft David Desktop",
    },
    "cartoon_05": {"am_onyx": "supertonic:M4"},
    "cartoon_06": {"af_sky": "sapi:Microsoft Zira Desktop"},
    "cartoon_07": {"am_puck": "supertonic:M5"},
    "cartoon_08": {"af_sky": "supertonic:F2", "am_onyx": "sapi:Microsoft David Desktop"},
    "cartoon_09": {"af_bella": "supertonic:F3"},
    "cartoon_10": {"am_puck": "supertonic:M1"},
}

# How a line is delivered. speed bends the tempo before synthesis; pitch is in
# semitones, gain scales the level, tremolo = (Hz, depth) adds a shake and
# breath mixes a short inhale just before the line. Any entry can be overridden
# per line with a dict instead of a name.
EMOTIONS = {
    "neutral": {},
    "happy": {"speed": 1.05, "pitch": 2.0, "gain": 1.05},
    "excited": {"speed": 1.12, "pitch": 3.5, "gain": 1.12, "tremolo": (8.0, 0.05)},
    "curious": {"speed": 1.02, "pitch": 1.5, "gain": 1.0},
    "nervous": {"speed": 1.1, "pitch": 1.2, "gain": 0.85, "tremolo": (7.0, 0.07), "breath": 0.15},
    "shock": {"speed": 1.18, "pitch": 4.5, "gain": 1.1, "breath": 0.18},
    "angry": {"speed": 1.1, "pitch": -1.0, "gain": 1.3, "tremolo": (15.0, 0.1)},
    "smug": {"speed": 0.95, "pitch": -1.5, "gain": 1.02},
    "deadpan": {"speed": 0.92, "pitch": -3.0, "gain": 0.95},
    "sad": {"speed": 0.86, "pitch": -2.5, "gain": 0.75},
    "whisper": {"speed": 0.95, "pitch": -1.0, "gain": 0.5},
}


def emotion_spec(emotion) -> dict:
    """A tag or dict as a full spec; unknown tags speak plain but say so."""
    if emotion is None:
        return {}
    if isinstance(emotion, dict):
        return dict(emotion)
    if emotion not in EMOTIONS:
        print(f"unknown emotion {emotion!r} - speaking it plain", flush=True)
        return {}
    return dict(EMOTIONS[emotion])


# Intonation: each clause of a line is spoken with its own contour, so
# questions rise, exclamations lift and ellipses trail off, then a short
# pause marks the punctuation. Pitch in semitones, speed as a multiplier.
_CLAUSE_PITCH = {",": -0.4, ";": -0.3, ":": -0.3, ".": -0.6, "!": 1.0, "?": 1.8, "…": -0.8}
_CLAUSE_SPEED = {",": 1.0, ".": 0.98, "?": 1.02, "!": 1.06, "…": 0.9}
_CLAUSE_GAIN = {"!": 1.15, "?": 1.05, "…": 0.9}
_PAUSES = {",": 0.06, ";": 0.08, ":": 0.08, ".": 0.12, "?": 0.15, "!": 0.12, "…": 0.18}


def _clauses(text: str) -> list[tuple[str, str]]:
    """Split a line at punctuation: [(words, punctuation), ...]."""
    text = re.sub(r"\.\.\.+", "…", text)
    out = []
    for m in re.finditer(r"([^,.;:!?…]+)([,.;:!?…]*)\s*", text):
        words, punct = m.group(1).strip(), m.group(2)
        if words:
            out.append((words, punct[-1:] if punct else ""))
    return out or [(text, "")]


# ---------------------------------------------------------------- wav io
def write_wav(path: Path, samples: np.ndarray, sr: int = SR):
    """samples: float -1..1, mono or (n, 2)."""
    path.parent.mkdir(parents=True, exist_ok=True)
    x = np.clip(samples, -1.0, 1.0)
    if x.ndim == 1:
        x = x[:, None]
    frames = (x * 32767).astype(np.int16)
    with wave.open(str(path), "wb") as w:
        w.setnchannels(frames.shape[1])
        w.setsampwidth(2)
        w.setframerate(sr)
        w.writeframes(frames.tobytes())


def read_wav(path: Path) -> tuple[np.ndarray, int]:
    with wave.open(str(path), "rb") as w:
        sr = w.getframerate()
        ch = w.getnchannels()
        raw = w.readframes(w.getnframes())
    x = np.frombuffer(raw, dtype=np.int16).astype(np.float32) / 32768.0
    if ch > 1:
        x = x.reshape(-1, ch).mean(axis=1)
    return x, sr


def _resample(x: np.ndarray, sr_from: int, sr_to: int) -> np.ndarray:
    if sr_from == sr_to or len(x) == 0:
        return x.astype(np.float32)
    n = int(round(len(x) * sr_to / sr_from))
    return np.interp(np.arange(n) * (sr_from / sr_to), np.arange(len(x)), x).astype(np.float32)


def _emotion_fx(x: np.ndarray, emo: dict, sr: int = SR) -> np.ndarray:
    """Gain and tremolo of one spoken line (pitch is applied by resampling)."""
    if not emo:
        return x
    x = x * float(emo.get("gain", 1.0))
    if "tremolo" in emo:
        hz, depth = emo["tremolo"]
        t = np.arange(len(x), dtype=np.float32) / sr
        x = x * (1.0 - depth + depth * 0.5 * (1.0 + np.sin(2 * np.pi * hz * t))).astype(np.float32)
    fade = int(0.005 * sr)
    if len(x) > 2 * fade:
        x[:fade] *= np.linspace(0, 1, fade, dtype=np.float32)
        x[-fade:] *= np.linspace(1, 0, fade, dtype=np.float32)
    return x.astype(np.float32)


def _breath(seconds: float, rnd: random.Random | None = None) -> np.ndarray:
    """A short soft inhale for tense lines."""
    rnd = rnd or random.Random(7)
    n = max(1, int(seconds * SR))
    noise = np.array([rnd.uniform(-1, 1) for _ in range(n)], dtype=np.float32)
    k = max(1, n // 24)
    noise = np.convolve(noise, np.ones(k, dtype=np.float32) / k, mode="same")
    env = np.sin(np.linspace(0, math.pi, n, dtype=np.float32)) ** 2
    return (noise * env * 0.035).astype(np.float32)


# ---------------------------------------------------------------- engines
class _Engines:
    """Lazy singletons for the heavy models."""

    kokoro = None
    supertonic = None


def parse_voice(spec: str) -> tuple[str, str]:
    if ":" in spec:
        engine, name = spec.split(":", 1)
        return engine, name
    return "kokoro", spec


def _kokoro(text: str, voice: str, speed: float) -> tuple[np.ndarray, int]:
    from kokoro_onnx import Kokoro

    if _Engines.kokoro is None:
        _Engines.kokoro = Kokoro(str(KOKORO_DIR / "kokoro-v1.0.onnx"), str(KOKORO_DIR / "voices-v1.0.bin"))
    lang = VOICE_LANG.get(voice[:1], "en-us")
    audio, sr = _Engines.kokoro.create(text, voice=voice, speed=speed, lang=lang)
    return np.asarray(audio, dtype=np.float32), sr


def _sapi(text: str, voice: str, speed: float, cache_dir: Path) -> tuple[np.ndarray, int]:
    """Speaks with a Windows voice through System.Speech, cached as wav."""
    key = hashlib.sha1(f"sapi|{voice}|{speed}|{text}".encode()).hexdigest()[:16]
    wav = cache_dir / f"{key}.wav"
    if not wav.exists():
        rate = max(-10, min(10, int(round((speed - 1.0) * 10))))
        safe_text = text.replace("'", "''")
        safe_voice = voice.replace("'", "''")
        ps = (
            "Add-Type -AssemblyName System.Speech; "
            "$s = New-Object System.Speech.Synthesis.SpeechSynthesizer; "
            f"$s.SelectVoice('{safe_voice}'); $s.Rate = {rate}; "
            f"$s.SetOutputToWaveFile('{wav}'); $s.Speak('{safe_text}'); $s.Dispose()"
        )
        subprocess.run(["powershell", "-NoProfile", "-Command", ps], check=True, capture_output=True)
    return read_wav(wav)


def _supertonic(text: str, style: str, speed: float) -> tuple[np.ndarray, int]:
    from supertonic import TTS

    if _Engines.supertonic is None:
        _Engines.supertonic = TTS(model="supertonic-3", model_dir=str(SUPERTONIC_DIR))
    voice = _Engines.supertonic.get_voice_style(style)
    audio, _duration = _Engines.supertonic.synthesize(text, voice_style=voice, lang="en", speed=max(0.7, min(2.0, speed)))
    return np.asarray(audio, dtype=np.float32).reshape(-1), 44100


def _synth(engine: str, name: str, text: str, speed: float, cache_dir: Path, spec: str) -> tuple[np.ndarray, int]:
    if engine == "kokoro":
        return _kokoro(text, name, speed)
    if engine == "sapi":
        return _sapi(text, name, speed, cache_dir)
    if engine == "supertonic":
        return _supertonic(text, name, speed)
    raise SystemExit(f"unknown voice engine {engine!r} in {spec!r}")


def speak_to(text: str, spec: str, speed: float, cache_dir: Path, emotion=None) -> Path:
    """One line spoken and cached as a 44.1 kHz mono wav; returns its path.

    The line is spoken clause by clause so punctuation gets real intonation -
    questions rise, exclamations lift, ellipses trail off - with a short pause.
    """
    engine, name = parse_voice(spec)
    emo = emotion_spec(emotion)
    tag = "|".join(f"{k}={emo[k]}" for k in sorted(emo))
    cache_dir.mkdir(parents=True, exist_ok=True)
    key = hashlib.sha1(f"v3|{engine}|{name}|{speed:.2f}|{tag}|{text}".encode()).hexdigest()[:16]
    wav = cache_dir / f"{key}.wav"
    if wav.exists():
        return wav
    base_f = 2.0 ** (float(emo.get("pitch", 0.0)) / 12.0)
    base_speed = float(speed) * float(emo.get("speed", 1.0))
    pieces: list[np.ndarray] = []
    for words, punct in _clauses(text):
        # Pitch is done by resampling, so the engine speaks at 1/f to keep the length.
        f = base_f * 2.0 ** (_CLAUSE_PITCH.get(punct, 0.0) / 12.0)
        clause_speed = base_speed / f * _CLAUSE_SPEED.get(punct, 1.0)
        audio, sr = _synth(engine, name, words, clause_speed, cache_dir, spec)
        audio = _resample(audio, int(sr), SR)
        if abs(f - 1.0) > 1e-3:
            audio = _resample(audio, SR, max(8000, int(round(SR / f))))
        pieces.append(audio * _CLAUSE_GAIN.get(punct, 1.0))
        if punct in _PAUSES:
            pieces.append(np.zeros(int(_PAUSES[punct] * SR), dtype=np.float32))
    audio = np.concatenate(pieces) if pieces else np.zeros(1, dtype=np.float32)
    audio = _trim(_emotion_fx(audio, emo))
    write_wav(wav, audio)
    return wav


def speak(text: str, spec: str, speed: float, cache_dir: Path, emotion=None) -> np.ndarray:
    """One line as 44.1 kHz mono (see speak_to for the cache)."""
    x, _ = read_wav(speak_to(text, spec, speed, cache_dir, emotion))
    return x


# ---------------------------------------------------------------- speech
def _trim(x: np.ndarray, thresh: float = 0.004) -> np.ndarray:
    """Drop near-silence at the edges so lines sit tighter on the timeline."""
    loud = np.where(np.abs(x) > thresh)[0]
    if len(loud) == 0:
        return x
    a = max(0, int(loud[0]) - int(0.02 * SR))
    b = min(len(x), int(loud[-1]) + int(0.05 * SR))
    return x[a:b]


def speech_track(lines, seconds: float, name: str) -> tuple[np.ndarray, list[str]]:
    """All lines spoken and placed on a 44.1 kHz timeline, mono.

    A line that would run into the next one is re-spoken a little faster first,
    so the conversation stays clean without moving its subtitles.
    """
    lines = list(lines)
    track = np.zeros(int(seconds * SR), dtype=np.float32)
    used: list[str] = []
    entries: list[dict] = []
    cast = CAST_OVERRIDES.get(name, {})
    cache = SPEECH_DIR / name
    prev_end = 0.0
    for idx, line in enumerate(lines):
        t, text, voice = line[:3]
        authored = voice
        speed, emotion = 1.0, None
        for extra in line[3:]:
            if isinstance(extra, (int, float)):
                speed = float(extra)
            elif isinstance(extra, (str, dict)):
                emotion = extra
        voice = cast.get(voice, voice)
        used.append(voice)
        emo = emotion_spec(emotion)
        if emo.get("breath"):
            inhale = _breath(float(emo["breath"]))
            i = int(max(0.0, t - len(inhale) / SR) * SR)
            j = min(len(track), i + len(inhale))
            if j > i:
                track[i:j] += inhale[: j - i]
        wav = speak_to(text, voice, speed, cache, emotion)
        x, _ = read_wav(wav)
        next_t = lines[idx + 1][0] if idx + 1 < len(lines) else seconds
        room = next_t - t - 0.06
        if room > 0.3 and len(x) / SR > room:
            faster = speed * (len(x) / SR) / room * 1.02
            if faster <= speed * 1.5:
                speed = faster
                wav = speak_to(text, voice, speed, cache, emotion)
                x, _ = read_wav(wav)
        dur = len(x) / SR
        entries.append({
            "t": round(t, 3),
            "dur": round(dur, 3),
            "voice": authored,
            "text": text,
            "emotion": emotion if isinstance(emotion, str) else None,
            "wav": wav.relative_to(HERE).as_posix(),
        })
        if t < prev_end - 0.02:
            print(
                f"[{name}] overlap: {t:.2f}s '{text[:42]}' starts {prev_end - t:.2f}s before the previous line ends",
                flush=True,
            )
        prev_end = max(prev_end, t + dur)
        start = int(t * SR)
        end = min(len(track), start + len(x))
        if end > start:
            track[start:end] += x[: end - start]
    (cache / "lines.json").write_text(
        json.dumps({"cartoon": name, "lines": entries}, indent=1, ensure_ascii=False), encoding="utf8"
    )
    return track, used


# ---------------------------------------------------------------- music
def _env(n: int, attack: float, decay: float, sr: int = SR) -> np.ndarray:
    """Attack/decay envelope of n samples."""
    a = max(1, int(attack * sr))
    env = np.ones(n, dtype=np.float32)
    a = min(a, n)
    env[:a] = np.linspace(0, 1, a, dtype=np.float32)
    tail = np.arange(n - a, dtype=np.float32) / sr
    env[a:] = np.exp(-tail / max(1e-3, decay)).astype(np.float32)
    return env


def _freq(midi: float) -> float:
    return 440.0 * 2.0 ** ((midi - 69) / 12.0)


def _soft(x: np.ndarray, k: int = 24) -> np.ndarray:
    """Gentle lowpass (exponential kernel) to take the edge off."""
    kern = (0.75 ** np.arange(k)).astype(np.float32)
    kern /= kern.sum()
    return np.convolve(x, kern, mode="same").astype(np.float32)


def _pluck(f: float, dur: float, sr: int = SR) -> np.ndarray:
    t = np.arange(int(dur * sr), dtype=np.float32) / sr
    x = 0.6 * np.sin(2 * np.pi * f * t) + 0.2 * np.sin(4 * np.pi * f * t) + 0.07 * np.sin(6 * np.pi * f * t)
    return (x * _env(len(t), 0.004, 0.2)).astype(np.float32)


def _bass(f: float, dur: float, sr: int = SR) -> np.ndarray:
    t = np.arange(int(dur * sr), dtype=np.float32) / sr
    x = np.sin(2 * np.pi * f * t) + 0.3 * np.sin(4 * np.pi * f * t)
    return (x * _env(len(t), 0.01, 0.5)).astype(np.float32)


def _pad(freqs, dur: float, sr: int = SR) -> np.ndarray:
    """A soft, slightly detuned chord swell."""
    t = np.arange(int(dur * sr), dtype=np.float32) / sr
    x = np.zeros_like(t)
    for i, f in enumerate(freqs):
        for det in (0.997, 1.0, 1.003):
            x += np.sin(2 * np.pi * f * det * t + i * 1.7)
    x /= max(1, len(freqs) * 3)
    x = _soft(x)
    a = min(len(t), int(0.2 * sr))
    env = np.ones_like(t)
    env[:a] = np.linspace(0, 1, a, dtype=np.float32)
    env[-a:] *= np.linspace(1, 0, a, dtype=np.float32)
    return (x * env * 0.8).astype(np.float32)


def _kick(sr: int = SR) -> np.ndarray:
    n = int(0.12 * sr)
    t = np.arange(n, dtype=np.float32) / sr
    f = 110 * np.exp(-t * 40) + 38
    x = np.sin(2 * np.pi * np.cumsum(f) / sr)
    return (x * _env(n, 0.001, 0.05)).astype(np.float32)


def _hat(sr: int = SR, rnd: random.Random | None = None) -> np.ndarray:
    rnd = rnd or random.Random(1)
    n = int(0.04 * sr)
    x = np.array([rnd.uniform(-1, 1) for _ in range(n)], dtype=np.float32)
    return (_soft(x, 6) * _env(n, 0.001, 0.012) * 0.6).astype(np.float32)


# Each mood brings its own mode, tempo and instrument mix; sections crossfade.
# Levels are deliberately low - the tune is a bed under the dialogue.
MOODS = {
    "light": dict(scale=[0, 2, 4, 5, 7, 9, 11], bpm=104, pad=0.12, bass=0.16, pluck=0.16, hat=0.35, kick=0.5,
                  progressions=[[0, 4, 5, 3], [0, 3, 4, 4]]),
    "upbeat": dict(scale=[0, 2, 4, 5, 7, 9, 11], bpm=118, pad=0.12, bass=0.2, pluck=0.26, hat=0.5, kick=0.9,
                   progressions=[[0, 4, 5, 3], [0, 5, 3, 4]]),
    "sly": dict(scale=[0, 2, 3, 5, 7, 8, 10], bpm=92, pad=0.14, bass=0.22, pluck=0.2, hat=0.35, kick=0.5,
                progressions=[[0, 3, 4, 4], [0, 2, 3, 4]]),
    "tender": dict(scale=[0, 2, 3, 5, 7, 9, 10], bpm=70, pad=0.16, bass=0.1, pluck=0.1, hat=0.0, kick=0.0,
                   shimmer=True, progressions=[[0, 5, 3, 4], [0, 3, 5, 4]]),
    "tense": dict(scale=[0, 1, 3, 5, 6, 8, 10], bpm=110, pad=0.12, bass=0.24, pluck=0.22, hat=0.45, kick=0.6,
                  progressions=[[0, 1, 0, 1], [0, 6, 5, 4]]),
    "suspense": dict(scale=[0, 2, 3, 5, 6, 8, 10], bpm=82, pad=0.15, bass=0.12, pluck=0.12, hat=0.2, kick=0.0,
                     progressions=[[0, 2, 1, 0], [0, 5, 6, 5]]),
}

# Emotion tag of a line -> the mood its scene's music takes.
EMOTION_MOOD = {
    "happy": "upbeat", "excited": "upbeat", "curious": "light",
    "smug": "sly", "deadpan": "sly",
    "sad": "tender", "whisper": "tender",
    "angry": "tense", "shock": "suspense", "nervous": "suspense",
}


def _line_emotion(line) -> str | None:
    for extra in line[3:]:
        if isinstance(extra, str):
            return extra
        if isinstance(extra, dict):
            return None
    return None


def scene_sections(cartoon) -> list[tuple[float, float, str]]:
    """(start, end, mood) per scene, from the emotion tags of the lines inside it."""
    scenes = list(getattr(cartoon, "SCENES", []))
    lines = list(getattr(cartoon, "LINES", []))
    if not scenes:
        return [(0.0, 60.0, "light")]
    out, at = [], 0.0
    for dur, _fn in scenes:
        moods = [
            EMOTION_MOOD.get(tag, "light")
            for line in lines
            if at <= line[0] < at + dur and (tag := _line_emotion(line))
        ]
        mood = max(set(moods), key=moods.count) if moods else "light"
        out.append((at, at + dur, mood))
        at += dur
    return out


def compose(seed: int, seconds: float, sections=None, sr: int = SR) -> np.ndarray:
    """A tune that follows the scenes: each section plays in its mood's mode and tempo."""
    rnd = random.Random(seed)
    key = rnd.choice([0, 2, 3, 5, 7, 9, 10])
    sections = sections or [(0.0, seconds, "light")]
    n = int(seconds * sr)
    music = np.zeros(n, dtype=np.float32)

    def put(x: np.ndarray, at: float, gain: float = 1.0):
        i = int(at * sr)
        j = min(n, i + len(x))
        if j > i and i >= 0:
            music[i:j] += x[: j - i] * gain

    for si, (start, end, mood_name) in enumerate(sections):
        m = MOODS.get(mood_name, MOODS["light"])
        scale = m["scale"]
        beat = 60.0 / m["bpm"]
        bar = 4 * beat
        prog = rnd.choice(m["progressions"])
        fade_in = 0.0 if si == 0 else 0.6
        fade_out = 0.0 if si == len(sections) - 1 else 0.6

        def degree(d: int, octave: int = 0) -> int:
            return 60 + key + scale[d % 7] + 12 * (d // 7 + octave)

        def edge(t: float) -> float:
            e = 1.0
            if fade_in:
                e = min(e, (t - start) / fade_in)
            if fade_out:
                e = min(e, (end - t) / fade_out)
            return max(0.0, min(1.0, e))

        bars = int(math.ceil(max(0.0, min(end, seconds) - start) / bar))
        for b in range(bars):
            at = start + b * bar
            if at >= min(end, seconds):
                break
            chord = prog[b % len(prog)]
            root = degree(chord, -1)

            def put_bar(x: np.ndarray, off: float, gain: float):
                put(x, at + off, gain * edge(at + off))

            put_bar(_pad([_freq(degree(chord + k)) for k in (0, 2, 4)], bar * 1.02), 0, m["pad"])
            put_bar(_bass(_freq(root), beat * 1.8), 0, m["bass"])
            if m["bass"] > 0.18:
                put_bar(_bass(_freq(root), beat * 1.6), 2 * beat, m["bass"] * 0.7)
            if m["kick"] > 0:
                put_bar(_kick(), 0, 0.22 * m["kick"])
                if m["kick"] > 0.8:
                    put_bar(_kick(), 2 * beat, 0.18 * m["kick"])
            for k in range(8):
                if k % 2 == 0 or m["hat"] <= 0:
                    continue
                put_bar(_hat(rnd=rnd), k * beat / 2, 0.05 * m["hat"])
            for k in range(8):
                if rnd.random() > m["pluck"] * 0.35:
                    continue
                step = rnd.choice([0, 2, 4, 7, 2, 4, 9, 0])
                put_bar(_pluck(_freq(degree(chord + step, 1)), beat * 0.9), k * beat / 2, 0.16)
            if m.get("shimmer"):
                for k in range(2):
                    put_bar(_pluck(_freq(degree(chord + 4, 2)), beat * 1.5), k * 2 * beat, 0.035)

    delay = int(0.25 * sr)
    echo = np.zeros_like(music)
    echo[delay:] = music[:-delay] * 0.28
    echo[2 * delay:] += music[:- 2 * delay] * 0.1
    music = music + echo

    fade_in = int(1.0 * sr)
    music[:fade_in] *= np.linspace(0, 1, fade_in, dtype=np.float32)
    fade_out = int(4.0 * sr)
    music[-fade_out:] *= np.linspace(1, 0, fade_out, dtype=np.float32)
    return music


# ---------------------------------------------------------------- sound assets
def _asset_catalog() -> dict[str, list[Path]]:
    """Downloaded Kenney sounds by pack folder (empty when assets.py never ran)."""
    out: dict[str, list[Path]] = {}
    if ASSETS.is_dir():
        for folder in sorted(ASSETS.iterdir()):
            files = sorted(folder.rglob("*.ogg"))
            if files:
                out[folder.name] = files
    return out


def load_sound(path: Path) -> np.ndarray:
    """A downloaded sfx file as 44.1 kHz mono, decoded once with ffmpeg."""
    key = hashlib.sha1(str(path).encode()).hexdigest()[:16]
    wav = SPEECH_DIR / "_sfx" / f"{key}.wav"
    if wav.exists():
        x, _ = read_wav(wav)
        return x
    ff = shutil.which("ffmpeg") or "ffmpeg"
    raw = subprocess.run(
        [ff, "-hide_banner", "-loglevel", "error", "-i", str(path), "-f", "f32le", "-ac", "1", "-ar", str(SR), "-"],
        check=True, capture_output=True,
    ).stdout
    x = np.frombuffer(raw, dtype=np.float32).copy()
    write_wav(wav, x)
    return x


def _sample(path: Path) -> np.ndarray:
    """A sound at a predictable level, whatever it was mastered at."""
    x = load_sound(path)
    peak = float(np.abs(x).max()) if len(x) else 0.0
    return x / peak if peak > 1e-6 else x


# Semantic sfx names a cartoon can cue with SFX = [(seconds, "impact"), ...]:
# pack folder and a file-name pattern to pick from it (first match wins).
SFX_KINDS = {
    "impact": ("impact-sounds", r"impactSoft|impactWood_medium|impactPlate_light"),
    "thud": ("impact-sounds", r"impactPunch_medium|impactPlate_heavy|impactWood_heavy"),
    "whoosh": ("digital-audio", r"phaseJump|phaserUp"),
    "pop": ("interface-sounds", r"click"),
    "ding": ("interface-sounds", r"confirmation"),
    "coin": ("rpg-audio", r"coin|metal"),
    "magic": ("rpg-audio", r"magic|spell|book"),
    "footstep": ("rpg-audio", r"footstep"),
    "door": ("rpg-audio", r"doorClose|creak"),
    "laser": ("sci-fi-sounds", r"laserSmall"),
    "powerup": ("digital-audio", r"powerUp"),
    "glitch": ("digital-audio", r"spaceTrash|phase"),
    "warp": ("sci-fi-sounds", r"engineCircular|thrusterFire"),
}


def _sfx_file(cat: dict[str, list[Path]], kind: str, rnd: random.Random) -> Path | None:
    pack, pattern = SFX_KINDS.get(kind, ("interface-sounds", "."))
    files = cat.get(pack, [])
    hits = [f for f in files if re.search(pattern, f.name)]
    if hits:
        return rnd.choice(hits)
    return rnd.choice(files) if files else None


def stings(seconds: float, sections, seed: int, cues=None) -> np.ndarray:
    """Jingles, mood-change hits and the cartoon's own SFX cues, from the CC0 packs."""
    track = np.zeros(int(seconds * SR), dtype=np.float32)
    cat = _asset_catalog()
    if not cat or not sections:
        return track
    rnd = random.Random(seed ^ 0x5F13)

    def put(x: np.ndarray, at: float, gain: float):
        i = int(max(0.0, at) * SR)
        j = min(len(track), i + len(x))
        if j > i:
            track[i:j] += x[: j - i] * gain

    jingles = cat.get("music-jingles", [])
    if jingles:
        families: dict[str, list[Path]] = {}
        for path in jingles:
            families.setdefault(re.sub(r"\d+$", "", path.stem), []).append(path)
        family = sorted(families[rnd.choice(sorted(families))])
        intro = rnd.choice(family)
        outro = rnd.choice([p for p in family if p != intro]) if len(family) > 1 else intro
        put(_sample(intro), 0.2, 0.07)
        put(_sample(outro), sections[-1][0] + 0.3, 0.055)

    hits = [p for p in cat.get("digital-audio", []) if re.search(r"phaseJump|powerUp", p.name)]
    hits = hits or cat.get("impact-sounds", [])
    for (start, _end, mood), (_s, _e, before) in zip(sections[1:], sections):
        if hits and mood != before:  # only when the scene actually changes mood
            put(_sample(rnd.choice(hits)), start - 0.3, 0.035)

    # The cartoon's own cues: SFX = [(seconds, "impact"), ...]
    for at, kind in cues or []:
        path = _sfx_file(cat, kind, rnd)
        if path is not None:
            put(_sample(path), float(at), 0.12 if kind in ("impact", "thud", "whoosh") else 0.09)
    return track


# ---------------------------------------------------------------- mixing
def duck_envelope(speech: np.ndarray, sr: int = SR, window: float = 0.25) -> np.ndarray:
    """1.0 where it is quiet, dropping towards 0.25 while someone speaks."""
    w = max(1, int(window * sr))
    env = np.abs(speech)
    kernel = np.ones(w, dtype=np.float32) / w
    env = np.convolve(env, kernel, mode="same")
    peak = env.max() if env.max() > 1e-6 else 1.0
    env = np.clip(env / (peak * 0.35), 0.0, 1.0)
    return 1.0 - 0.85 * env


def _rms(x: np.ndarray) -> float:
    return float(np.sqrt(np.mean(np.square(x.astype(np.float64)))))


def add_audio(cartoon, seconds: float = 60.0) -> Path:
    script = Path(cartoon.__file__)
    mp4 = script.with_suffix(".mp4")
    if not mp4.exists():
        raise SystemExit(f"{mp4} is missing - render the cartoon first")
    lines = getattr(cartoon, "LINES", [])
    name = script.stem
    work = SPEECH_DIR / name
    work.mkdir(parents=True, exist_ok=True)

    if lines:
        speech, used = speech_track(lines, seconds, name)
    else:
        speech, used = np.zeros(int(seconds * SR), dtype=np.float32), []
    speech = speech[: int(seconds * SR)]
    if len(speech) < int(seconds * SR):
        speech = np.pad(speech, (0, int(seconds * SR) - len(speech)))

    # Loudness-balanced mix: speech and stings on top, the tune ducked under them.
    if _rms(speech) > 1e-4:
        speech = speech / _rms(speech) * 0.08
        # Soft-limit the speech spikes so they don't force the whole mix down.
        speech = np.tanh(speech / 0.3) * 0.3
    sections = scene_sections(cartoon)
    seed = sum(ord(c) for c in name)
    music = compose(seed, seconds, sections)
    music = music / max(1e-6, _rms(music)) * 0.03
    sting = stings(seconds, sections, seed, getattr(cartoon, "SFX", []))
    if len(sting) < len(speech):
        sting = np.pad(sting, (0, len(speech) - len(sting)))
    foreground = speech + sting[: len(speech)]
    mix = foreground + music[: len(speech)] * duck_envelope(foreground)
    peak = float(np.abs(mix).max())
    if peak > 0:
        mix = mix * (0.95 / peak)
    final = work / "mix.wav"
    write_wav(final, mix)

    tmp = mp4.with_name(mp4.stem + ".audio.tmp.mp4")
    ff = shutil.which("ffmpeg") or "ffmpeg"
    subprocess.run(
        [ff, "-hide_banner", "-loglevel", "error", "-y", "-i", str(mp4), "-i", str(final),
         "-map", "0:v", "-map", "1:a", "-c:v", "copy", "-c:a", "aac", "-b:a", "160k", "-shortest", str(tmp)],
        check=True,
    )
    os.replace(tmp, mp4)
    engines = sorted({parse_voice(v)[0] for v in used})
    print(f"[{name}] {len(lines)} lines over {', '.join(engines) or 'silence'} -> {mp4}")
    return mp4


def prepare(cartoon) -> Path:
    """Speak every line and write the acting manifest (no mix, no mp4 needed).

    The renderer reads `_speech/<cartoon>/lines.json` through acting.Acting to
    lip-sync its faces, so run this once before rendering.
    """
    name = Path(cartoon.__file__).stem
    seconds = sum(d for d, _ in getattr(cartoon, "SCENES", [])) or 60.0
    speech_track(getattr(cartoon, "LINES", []), seconds, name)
    return SPEECH_DIR / name / "lines.json"


def main():
    path = sys.argv[1]
    sys.path.insert(0, os.path.dirname(os.path.abspath(path)))
    spec = importlib.util.spec_from_file_location(os.path.basename(path).replace(".py", ""), path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    if "--prepare" in sys.argv[2:]:
        print(f"prepared {prepare(mod)}")
        return
    total = sum(d for d, _ in getattr(mod, "SCENES", [])) or 60.0
    add_audio(mod, total)


if __name__ == "__main__":
    main()

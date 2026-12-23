"""Speech and music for the cartoons.

A cartoon module can declare dialogue, timed to its bubbles:

    LINES = [(start_seconds, "text", "voice"), ...]

with an optional 4th item = speaking speed. A voice is either a bare Kokoro key
(`af_heart`) or `engine:name`:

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

`python cartoon_audio.py cartoon_01.py` speaks the lines, composes a tune, mixes
speech over ducked music and replaces the audio track of the rendered mp4.
"""

from __future__ import annotations

import hashlib
import importlib.util
import math
import os
import random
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


def speak(text: str, spec: str, speed: float, cache_dir: Path) -> np.ndarray:
    """One line as 44.1 kHz mono, cached per engine/voice/speed/text."""
    engine, name = parse_voice(spec)
    cache_dir.mkdir(parents=True, exist_ok=True)
    key = hashlib.sha1(f"{engine}|{name}|{speed}|{text}".encode()).hexdigest()[:16]
    wav = cache_dir / f"{key}.wav"
    if wav.exists():
        x, _ = read_wav(wav)
        return x
    if engine == "kokoro":
        audio, sr = _kokoro(text, name, speed)
    elif engine == "sapi":
        audio, sr = _sapi(text, name, speed, cache_dir)
    elif engine == "supertonic":
        audio, sr = _supertonic(text, name, speed)
    else:
        raise SystemExit(f"unknown voice engine {engine!r} in {spec!r}")
    audio = _resample(audio, int(sr), SR)
    write_wav(wav, audio)
    return audio


# ---------------------------------------------------------------- speech
def speech_track(lines, seconds: float, name: str) -> tuple[np.ndarray, list[str]]:
    """All lines spoken and placed on a 44.1 kHz timeline, mono."""
    track = np.zeros(int(seconds * SR), dtype=np.float32)
    used: list[str] = []
    cast = CAST_OVERRIDES.get(name, {})
    cache = SPEECH_DIR / name
    for line in lines:
        t, text, voice = line[:3]
        speed = float(line[3]) if len(line) > 3 else 1.0
        voice = cast.get(voice, voice)
        used.append(voice)
        x = speak(text, voice, speed, cache)
        start = int(t * SR)
        end = min(len(track), start + len(x))
        if end > start:
            track[start:end] += x[: end - start]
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


def _pluck(f: float, dur: float, sr: int = SR) -> np.ndarray:
    t = np.arange(int(dur * sr), dtype=np.float32) / sr
    x = 0.6 * np.sin(2 * np.pi * f * t) + 0.25 * np.sin(4 * np.pi * f * t) + 0.1 * np.sin(6 * np.pi * f * t)
    return (x * _env(len(t), 0.004, 0.22)).astype(np.float32)


def _bass(f: float, dur: float, sr: int = SR) -> np.ndarray:
    t = np.arange(int(dur * sr), dtype=np.float32) / sr
    x = np.sin(2 * np.pi * f * t) + 0.3 * np.sin(4 * np.pi * f * t)
    return (x * _env(len(t), 0.01, 0.5)).astype(np.float32)


def _pad(freqs, dur: float, sr: int = SR) -> np.ndarray:
    t = np.arange(int(dur * sr), dtype=np.float32) / sr
    x = sum(np.sin(2 * np.pi * f * t + i) for i, f in enumerate(freqs)) / max(1, len(freqs))
    a = int(0.15 * sr)
    env = np.ones(len(t), dtype=np.float32)
    a = min(a, len(t))
    env[:a] = np.linspace(0, 1, a, dtype=np.float32)
    env[-a:] *= np.linspace(1, 0, a, dtype=np.float32)
    return (x * env * 0.5).astype(np.float32)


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
    return (x * _env(n, 0.001, 0.012) * 0.5).astype(np.float32)


SCALE = [0, 2, 4, 5, 7, 9, 11]


def compose(seed: int, seconds: float = 60.0, sr: int = SR) -> np.ndarray:
    """A cheerful 60 s tune: bass, plucked melody with echo, pad and light drums."""
    rnd = random.Random(seed)
    key = rnd.choice([0, 2, 3, 5, 7, 9, 10])
    bpm = rnd.choice([100, 108, 116, 124])
    beat = 60.0 / bpm
    bar = 4 * beat
    prog = rnd.choice([[0, 4, 5, 3], [0, 3, 4, 4], [0, 5, 3, 4], [0, 4, 3, 4]])

    def degree(d: int, octave: int = 0) -> int:
        return 60 + key + SCALE[d % 7] + 12 * (d // 7 + octave)

    n = int(seconds * sr)
    music = np.zeros(n, dtype=np.float32)

    def put(x: np.ndarray, at: float, gain: float = 1.0):
        i = int(at * sr)
        j = min(n, i + len(x))
        if j > i:
            music[i:j] += x[: j - i] * gain

    kick, hat = _kick(), _hat(rnd=rnd)
    bars = int(math.ceil(seconds / bar))
    for b in range(bars):
        at = b * bar
        if at >= seconds:
            break
        chord = prog[b % len(prog)]
        root = degree(chord, -1)
        put(_pad([_freq(degree(chord + k, 0)) for k in (0, 2, 4)], bar * 1.05), at, 0.16)
        put(_bass(_freq(root), beat * 1.8), at, 0.30)
        put(_bass(_freq(root), beat * 1.6), at + 2 * beat, 0.26)
        for k in range(2):
            put(kick, at + k * 2 * beat, 0.35)
        for k in range(8):
            put(hat, at + k * beat / 2, 0.10 if k % 2 else 0.05)
        for k in range(8):
            if rnd.random() < 0.28:
                continue
            step = rnd.choice([0, 2, 4, 7, 2, 4, 9, 0])
            midi = degree(chord + step, 1)
            put(_pluck(_freq(midi), beat * 0.9), at + k * beat / 2, 0.22)

    delay = int(beat / 2 * sr)
    echo = np.zeros_like(music)
    echo[delay:] = music[:-delay] * 0.3
    echo[2 * delay:] += music[:- 2 * delay] * 0.12
    music = music + echo

    fade_in = int(1.0 * sr)
    music[:fade_in] *= np.linspace(0, 1, fade_in, dtype=np.float32)
    fade_out = int(4.0 * sr)
    music[-fade_out:] *= np.linspace(1, 0, fade_out, dtype=np.float32)
    return music


# ---------------------------------------------------------------- mixing
def duck_envelope(speech: np.ndarray, sr: int = SR, window: float = 0.25) -> np.ndarray:
    """1.0 where it is quiet, dropping towards 0.25 while someone speaks."""
    w = max(1, int(window * sr))
    env = np.abs(speech)
    kernel = np.ones(w, dtype=np.float32) / w
    env = np.convolve(env, kernel, mode="same")
    peak = env.max() if env.max() > 1e-6 else 1.0
    env = np.clip(env / (peak * 0.35), 0.0, 1.0)
    return 1.0 - 0.75 * env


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

    # Loudness-balanced mix: speech clearly on top, the tune well under it.
    if _rms(speech) > 1e-4:
        speech = speech / _rms(speech) * 0.08
        # Soft-limit the speech spikes so they don't force the whole mix down.
        speech = np.tanh(speech / 0.3) * 0.3
    seed = sum(ord(c) for c in name)
    music = compose(seed, seconds)
    music = music / max(1e-6, _rms(music)) * 0.035
    mix = speech + music[: len(speech)] * duck_envelope(speech)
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


def main():
    path = sys.argv[1]
    sys.path.insert(0, os.path.dirname(os.path.abspath(path)))
    spec = importlib.util.spec_from_file_location(os.path.basename(path).replace(".py", ""), path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    total = sum(d for d, _ in getattr(mod, "SCENES", [])) or 60.0
    add_audio(mod, total)


if __name__ == "__main__":
    main()

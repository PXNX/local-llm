"""Lilith film soundtrack: narration, scene-fitted score, SFX -> lilith_audio.wav.

Reuses the cartoon studio's voice, music and CC0 sound-pack machinery
(examples/cartoons/cartoon_audio.py) on the film's 120 s timeline:
0-7 s Three.js title, 7-113 s Blender film, 113-120 s Three.js outro.

    python lilith_audio.py          # speak, mix, write lilith_audio.wav
"""

from __future__ import annotations

import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "cartoons"))

import cartoon_audio as ca  # noqa: E402

TOTAL = 120.0
V = "kokoro:af_heart"  # the narrator

# (global seconds, text, voice, emotion) - aligned with the beats of lilith_film.py
LINES = [
    (8.4, "In a small apartment, on a very green sofa, lived a cat named Lilith.", V, "happy"),
    (13.8, "Every afternoon began the same way: a stretch, a yawn, and a very important sit.", V, "happy"),
    (20.0, "Then one day, a small blue ball came bouncing across the rug.", V, "curious"),
    (24.3, "Lilith crouched. She wiggled...", V, "excited"),
    (27.5, "She pounced! The ball rolled away, completely unimpressed.", V, "excited"),
    (32.6, "So she sat on the rug, and pretended that was exactly what she meant to do.", V, "smug"),
    (39.2, "The ball stopped. Lilith gave it one gentle tap, just to show who was in charge.", V, "smug"),
    (46.3, "The ball rolled under the window. And Lilith followed.", V, "happy"),
    (51.0, "From up here, the whole world looked brand new.", V, "happy"),
    (54.2, "Then, a moth fluttered past her nose.", V, "curious"),
    (57.0, "Lilith reached out to swat it...", V, "excited"),
    (60.6, "The moth flew away. Lilith... did not.", V, "deadpan"),
    (64.2, "She sat on the rug and looked up at the empty window.", V, "sad"),
    (68.0, "Outside, the sky turned from blue to silver, and the room grew quiet.", V, "neutral"),
    (73.2, "The little moth came back, dancing in the moonlight.", V, "happy"),
    (77.8, "Lilith watched it float up, up, all the way to the moon.", V, "happy"),
    (82.8, "Tonight, she didn't jump. She just watched, and listened to the quiet.", V, "whisper"),
    (88.8, "The city lights blinked on, one by one, and the stars came out to say hello.", V, "happy"),
    (94.6, "On the windowsill, under the moon, Lilith curled into a soft round cloud.", V, "happy"),
    (100.8, "And somewhere, a very green sofa waited for tomorrow.", V, "happy"),
    (105.8, "Goodnight, Lilith.", V, "whisper"),
]

# (start, end, mood) - moods are cartridge_audio.MOODS keys
SECTIONS = [
    (0.0, 7.0, "tender"),
    (7.0, 15.6, "light"),
    (15.6, 26.2, "sly"),
    (26.2, 32.0, "upbeat"),
    (32.0, 39.4, "light"),
    (39.4, 47.2, "sly"),
    (47.2, 54.8, "light"),
    (54.8, 59.0, "tense"),
    (59.0, 71.5, "suspense"),
    (71.5, 120.0, "tender"),
]

# (seconds, kind) - matched to what happens on screen
SFX = [
    (15.6, "pop"), (16.0, "pop"), (16.4, "pop"), (18.6, "impact"),
    (26.3, "whoosh"), (27.05, "thud"), (38.7, "pop"), (44.6, "impact"),
    (49.6, "whoosh"), (50.15, "thud"), (59.1, "whoosh"), (59.3, "thud"),
    (70.4, "whoosh"), (71.0, "thud"), (113.0, "ding"),
]


def main() -> Path:
    n = int(TOTAL * ca.SR)
    speech, used = ca.speech_track(LINES, TOTAL, "lilith")
    speech = np.pad(speech[:n], (0, max(0, n - len(speech))))
    speech = speech / ca._rms(speech) * 0.08
    speech = np.tanh(speech / 0.3) * 0.3

    seed = sum(ord(c) for c in "lilith")
    music = ca.compose(seed, TOTAL, SECTIONS)
    music = music / max(1e-6, ca._rms(music)) * 0.03
    sting = ca.stings(TOTAL, SECTIONS, seed, SFX)
    sting = np.pad(sting[:n], (0, max(0, n - len(sting))))
    foreground = speech + sting[:n]
    mix = foreground + music[:n] * ca.duck_envelope(foreground)
    peak = float(np.abs(mix).max())
    if peak > 0:
        mix = mix * (0.95 / peak)
    out = HERE / "lilith_audio.wav"
    ca.write_wav(out, mix)
    print(f"wrote {out} ({len(mix) / ca.SR:.1f}s, {len(LINES)} lines over {', '.join(sorted(set(used)))})")
    return out


if __name__ == "__main__":
    main()

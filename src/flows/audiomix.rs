use std::path::{Path, PathBuf};

use eframe::egui;
use serde::{Deserialize, Serialize};

use super::widgets as w;
use super::{Flow, Llm, Needs, each, filled, flag, num, opt, out_or};

const AUDIO: (&str, &[&str]) = ("Audio", &["mp3","wav","m4a","flac","ogg","aac"]);

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct AudioMix {
    voice: String,
    music: String,
    sfx: Vec<String>,
    format: String,
    music_volume: f32,
    duck: f32,
    fade_in: f32,
    fade_out: f32,
    loudnorm: bool,
    out: String,
}

impl Default for AudioMix {
    fn default() -> Self {
        Self { voice: String::new(), music: String::new(), sfx: Vec::new(), format: "mp3".into(), music_volume: 0.20, duck: 8.0, fade_in: 0.5, fade_out: 1.0, loudnorm: true, out: String::new() }
    }
}

impl Flow for AudioMix {
    fn title(&self) -> &'static str { "Audio Mix / Ducking" }
    fn blurb(&self) -> &'static str { "Mix voiceover with music bed and SFX. Sidechain ducking, fades, loudness normalization. ffmpeg-based." }
    fn script(&self) -> &'static str { "workflows/audio/mix_audio.py" }
    fn rust_tool(&self) -> Option<&'static str> { Some("audio-mix") }

    fn ui(&mut self, ui: &mut egui::Ui, _root: &Path) {
        w::form(ui, "audiomix", |ui| {
            w::label(ui, "Voiceover", "main speech track"); w::file(ui, &mut self.voice, AUDIO, "voice audio"); ui.end_row();
            w::label(ui, "Music bed", "optional background music (looped)"); w::file(ui, &mut self.music, AUDIO, "music"); ui.end_row();
            w::label(ui, "SFX layers", "optional extra audio layers"); w::list(ui, "mix-sfx", &mut self.sfx, "sfx file", Some(AUDIO), false); ui.end_row();
            w::label(ui, "Music volume", "before ducking"); ui.add(egui::Slider::new(&mut self.music_volume, 0.0..=1.0)); ui.end_row();
            w::label(ui, "Ducking", "sidechain ratio"); ui.add(egui::Slider::new(&mut self.duck, 1.5..=20.0)); ui.end_row();
            w::label(ui, "Fade in/out", "seconds"); ui.horizontal(|ui| { ui.add(egui::DragValue::new(&mut self.fade_in).range(0.0..=10.0).speed(0.1)); ui.add(egui::DragValue::new(&mut self.fade_out).range(0.0..=10.0).speed(0.1)); }); ui.end_row();
            w::label(ui, "Format", ""); w::choice(ui, "mix-fmt", &mut self.format, &[("mp3","MP3"),("wav","WAV"),("m4a","M4A")]); ui.end_row();
            w::label(ui, "Loudnorm", "EBU R128"); ui.checkbox(&mut self.loudnorm, "normalize loudness"); ui.end_row();
            w::label(ui, "Output", "file or folder"); w::file(ui, &mut self.out, ("Audio", &["mp3","wav","m4a"]), "output file/folder"); ui.end_row();
        });
    }

    fn args(&self) -> Result<Vec<String>, String> {
        if self.voice.trim().is_empty() { return Err("choose a voiceover file".into()); }
        if !Path::new(self.voice.trim()).exists() { return Err(format!("not found: {}", self.voice)); }
        let mut a = vec!["--voice".into(), self.voice.trim().into()];
        opt(&mut a, "--music", &self.music);
        each(&mut a, "--sfx", &filled(&self.sfx));
        opt(&mut a, "--format", &self.format);
        num(&mut a, "--music-volume", self.music_volume, 0.20);
        num(&mut a, "--duck", self.duck, 8.0);
        num(&mut a, "--fade-in", self.fade_in, 0.5);
        num(&mut a, "--fade-out", self.fade_out, 1.0);
        flag(&mut a, "--loudnorm", self.loudnorm);
        opt(&mut a, "--out", &self.out);
        Ok(a)
    }

    fn needs(&self, _llm: &Llm) -> Needs { Needs::default() }
    fn out_dir(&self, root: &Path) -> PathBuf { out_or(&self.out, root.join("audio").join("out")) }
    fn drop_files(&mut self, files: Vec<PathBuf>) {
        if let Some(f) = files.into_iter().next() { if self.voice.trim().is_empty() { self.voice = f.display().to_string(); } else if self.music.trim().is_empty() { self.music = f.display().to_string(); } else { self.sfx.push(f.display().to_string()); } }
    }
}

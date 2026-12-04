use std::path::{Path, PathBuf};

use eframe::egui;
use serde::{Deserialize, Serialize};

use super::widgets as w;
use super::{Flow, Llm, Needs, num, opt, out_or};

const TEXT: (&str, &[&str]) = ("Text/Markdown", &["txt", "md"]);
const AUDIO: (&str, &[&str]) = ("Audio", &["mp3", "wav", "m4a", "flac", "ogg"]);

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Podcast {
    input: String,
    title: String,
    lang: String,
    voice_engine: String,
    tts_model: String,
    music: String,
    music_volume: f32,
    gap_ms: u32,
    format: String,
    out: String,
}

impl Default for Podcast {
    fn default() -> Self {
        Self { input: String::new(), title: "Podcast".into(), lang: "English".into(), voice_engine: "auto".into(), tts_model: String::new(), music: String::new(), music_volume: 0.12, gap_ms: 450, format: "mp3".into(), out: String::new() }
    }
}

impl Flow for Podcast {
    fn title(&self) -> &'static str { "Podcast / Voiceover" }
    fn blurb(&self) -> &'static str { "Turn a script into narrated audio with chapters, SRT, optional music bed, and loudness normalization." }
    fn script(&self) -> &'static str { "workflows/podcast/make_podcast.py" }

    fn ui(&mut self, ui: &mut egui::Ui, _root: &Path) {
        w::form(ui, "podcast", |ui| {
            w::label(ui, "Script", "txt/md; use 'Speaker: line' and # chapter headings"); w::file(ui, &mut self.input, TEXT, "script"); ui.end_row();
            w::label(ui, "Title", ""); ui.text_edit_singleline(&mut self.title); ui.end_row();
            w::label(ui, "Language", "TTS language"); ui.text_edit_singleline(&mut self.lang); ui.end_row();
            w::label(ui, "Voice engine", "auto/kokoro/sapi/hf/breeze"); w::choice(ui, "pod-voice", &mut self.voice_engine, &[("auto","Auto"),("kokoro","Kokoro"),("sapi","Windows SAPI"),("hf","HF TTS"),("breeze","Breeze")]); ui.end_row();
            w::label(ui, "HF TTS model", "optional, for hf engine"); ui.text_edit_singleline(&mut self.tts_model); ui.end_row();
            w::label(ui, "Music bed", "optional background music"); w::file(ui, &mut self.music, AUDIO, "music"); ui.end_row();
            w::label(ui, "Music volume", "before ducking"); ui.add(egui::Slider::new(&mut self.music_volume, 0.0..=1.0)); ui.end_row();
            w::label(ui, "Gap (ms)", "pause between segments"); ui.add(egui::DragValue::new(&mut self.gap_ms).range(0..=5000)); ui.end_row();
            w::label(ui, "Format", ""); w::choice(ui, "pod-fmt", &mut self.format, &[("mp3","MP3"),("wav","WAV"),("m4a","M4A")]); ui.end_row();
            w::label(ui, "Output folder", ""); w::folder(ui, &mut self.out, "default: podcast/out"); ui.end_row();
        });
    }

    fn args(&self) -> Result<Vec<String>, String> {
        if self.input.trim().is_empty() { return Err("choose a script file".into()); }
        if !Path::new(self.input.trim()).exists() { return Err(format!("not found: {}", self.input)); }
        let mut a = vec!["--input".into(), self.input.trim().into()];
        opt(&mut a, "--title", &self.title);
        opt(&mut a, "--lang", &self.lang);
        opt(&mut a, "--voice-engine", &self.voice_engine);
        opt(&mut a, "--tts-model", &self.tts_model);
        opt(&mut a, "--music", &self.music);
        num(&mut a, "--music-volume", self.music_volume, 0.12);
        if self.gap_ms != 450 { a.extend(["--gap-ms".into(), self.gap_ms.to_string()]); }
        opt(&mut a, "--format", &self.format);
        opt(&mut a, "--out", &self.out);
        Ok(a)
    }

    fn needs(&self, _llm: &Llm) -> Needs { Needs::default() }
    fn out_dir(&self, root: &Path) -> PathBuf { out_or(&self.out, root.join("podcast").join("out")) }
    fn drop_files(&mut self, files: Vec<PathBuf>) { if let Some(f)=files.into_iter().next() { self.input=f.display().to_string(); } }
}

use std::path::{Path, PathBuf};

use eframe::egui;
use serde::{Deserialize, Serialize};

use super::widgets as w;
use super::{Flow, Llm, Needs, flag, opt, out_or};

const MEDIA: (&str, &[&str]) = ("Media", &["mp4","mov","mkv","webm","avi","mp3","wav","m4a","flac"]);
const CAPS: (&str, &[&str]) = ("Captions", &["srt","vtt","ass"]);

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Captions {
    input: String,
    captions: String,
    transcribe: bool,
    whisper_model: String,
    lang: String,
    burn: bool,
    font_size: u32,
    out: String,
}

impl Default for Captions {
    fn default() -> Self {
        Self { input: String::new(), captions: String::new(), transcribe: false, whisper_model: "small".into(), lang: String::new(), burn: false, font_size: 42, out: String::new() }
    }
}

impl Flow for Captions {
    fn title(&self) -> &'static str { "Auto-Subtitle / Caption" }
    fn blurb(&self) -> &'static str { "Use existing SRT/VTT or transcribe with faster-whisper (if installed), generate styled ASS, and optionally burn captions into video." }
    fn script(&self) -> &'static str { "workflows/captions/make_captions.py" }

    fn ui(&mut self, ui: &mut egui::Ui, _root: &Path) {
        w::form(ui, "captions", |ui| {
            w::label(ui, "Input media", ""); w::file(ui, &mut self.input, MEDIA, "media"); ui.end_row();
            w::label(ui, "Captions file", "optional existing SRT/VTT/ASS"); w::file(ui, &mut self.captions, CAPS, "captions"); ui.end_row();
            w::label(ui, "Transcribe", "requires faster-whisper installed"); ui.checkbox(&mut self.transcribe, "transcribe when possible"); ui.end_row();
            w::label(ui, "Whisper model", "faster-whisper model name"); ui.text_edit_singleline(&mut self.whisper_model); ui.end_row();
            w::label(ui, "Language", "optional language code"); ui.text_edit_singleline(&mut self.lang); ui.end_row();
            w::label(ui, "Burn in", "render captions into video"); ui.checkbox(&mut self.burn, "burn captions"); ui.end_row();
            w::label(ui, "Font size", "ASS style font size"); ui.add(egui::DragValue::new(&mut self.font_size).range(12..=120)); ui.end_row();
            w::label(ui, "Output folder", ""); w::folder(ui, &mut self.out, "default: captions/out"); ui.end_row();
        });
    }

    fn args(&self) -> Result<Vec<String>, String> {
        if self.input.trim().is_empty() { return Err("choose input media".into()); }
        if !Path::new(self.input.trim()).exists() { return Err(format!("not found: {}", self.input)); }
        let mut a = vec!["--input".into(), self.input.trim().into()];
        opt(&mut a, "--captions", &self.captions);
        flag(&mut a, "--transcribe", self.transcribe);
        opt(&mut a, "--whisper-model", &self.whisper_model);
        opt(&mut a, "--lang", &self.lang);
        flag(&mut a, "--burn", self.burn);
        if self.font_size != 42 { a.extend(["--font-size".into(), self.font_size.to_string()]); }
        opt(&mut a, "--out", &self.out);
        Ok(a)
    }

    fn needs(&self, _llm: &Llm) -> Needs { Needs::default() }
    fn out_dir(&self, root: &Path) -> PathBuf { out_or(&self.out, root.join("captions").join("out")) }
    fn drop_files(&mut self, files: Vec<PathBuf>) { if let Some(f)=files.into_iter().next() { self.input=f.display().to_string(); } }
}

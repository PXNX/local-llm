use std::path::{Path, PathBuf};

use eframe::egui;
use serde::{Deserialize, Serialize};

use super::widgets as w;
use super::{Flow, Llm, Needs, each, filled, flag, opt, out_or};

const MEDIA: (&str, &[&str]) = ("Media", &["mp4","mov","mkv","webm","avi","mp3","wav","flac","m4a","png","jpg","jpeg","webp"]);

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct MediaQa {
    inputs: Vec<String>,
    strict: bool,
    out: String,
}

impl Default for MediaQa {
    fn default() -> Self {
        Self { inputs: vec![String::new()], strict: false, out: String::new() }
    }
}

impl Flow for MediaQa {
    fn title(&self) -> &'static str { "Media QA" }
    fn blurb(&self) -> &'static str { "Check media files for delivery issues: duration, streams, resolution/fps, loudness, silence, black frames. Produces JSON + Markdown report." }
    fn script(&self) -> &'static str { "workflows/qa/check_media.py" }
    fn rust_tool(&self) -> Option<&'static str> { Some("media-qa") }

    fn ui(&mut self, ui: &mut egui::Ui, _root: &Path) {
        w::form(ui, "mediaqa", |ui| {
            w::label(ui, "Media files", "video/audio files to check");
            w::list(ui, "qa-inputs", &mut self.inputs, "media file", Some(MEDIA), false);
            ui.end_row();
            w::label(ui, "Strict", "exit with error on warnings/fails");
            ui.checkbox(&mut self.strict, "strict mode");
            ui.end_row();
            w::label(ui, "Output folder", "");
            w::folder(ui, &mut self.out, "default: qa/out");
            ui.end_row();
        });
    }

    fn args(&self) -> Result<Vec<String>, String> {
        let files = filled(&self.inputs);
        if files.is_empty() { return Err("add at least one media file".into()); }
        for f in &files { if !Path::new(f).exists() { return Err(format!("not found: {f}")); } }
        let mut a = Vec::new();
        each(&mut a, "--input", &files);
        flag(&mut a, "--strict", self.strict);
        opt(&mut a, "--out", &self.out);
        Ok(a)
    }

    fn needs(&self, _llm: &Llm) -> Needs { Needs::default() }
    fn out_dir(&self, root: &Path) -> PathBuf { out_or(&self.out, root.join("qa").join("out")) }
    fn drop_files(&mut self, files: Vec<PathBuf>) {
        if self.inputs.len()==1 && self.inputs[0].trim().is_empty() { self.inputs.clear(); }
        self.inputs.extend(files.into_iter().map(|f| f.display().to_string()));
    }
}

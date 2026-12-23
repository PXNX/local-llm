use std::path::{Path, PathBuf};

use eframe::egui;
use serde::{Deserialize, Serialize};

use super::widgets as w;
use super::{Flow, Llm, Needs, filled, opt, out_or};

const VIDEO: (&str, &[&str]) = ("Video", &["mp4","mov","mkv","webm","avi"]);

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct SocialExport {
    input: String,
    presets: Vec<String>,
    mode: String,
    captions: String,
    title: String,
    brand_kit: String,
    out: String,
}

impl Default for SocialExport {
    fn default() -> Self {
        Self { input: String::new(), presets: vec!["vertical".into(),"square".into(),"landscape".into()], mode: "crop".into(), captions: String::new(), title: String::new(), brand_kit: String::new(), out: String::new() }
    }
}

impl Flow for SocialExport {
    fn title(&self) -> &'static str { "Social Export Pack" }
    fn blurb(&self) -> &'static str { "Export one video into social presets (vertical/square/landscape/portrait) with crop/pad, captions, title, and brand kit." }
    fn script(&self) -> &'static str { "workflows/social/export_social.py" }
    fn rust_tool(&self) -> Option<&'static str> { Some("social") }

    fn ui(&mut self, ui: &mut egui::Ui, _root: &Path) {
        w::form(ui, "social", |ui| {
            w::label(ui, "Input video", ""); w::file(ui, &mut self.input, VIDEO, "video"); ui.end_row();
            w::label(ui, "Presets", "vertical/square/landscape/portrait"); w::list(ui, "social-presets", &mut self.presets, "preset", None, false); ui.end_row();
            w::label(ui, "Mode", "crop fill or pad fit"); w::choice(ui, "social-mode", &mut self.mode, &[("crop","Crop fill"),("pad","Pad fit")]); ui.end_row();
            w::label(ui, "Captions", "optional .srt/.ass to burn in"); w::file(ui, &mut self.captions, ("Captions", &["srt","ass","vtt"]), "captions"); ui.end_row();
            w::label(ui, "Title", "optional title overlay"); ui.text_edit_singleline(&mut self.title); ui.end_row();
            w::label(ui, "Brand kit", "optional brand_kit.json"); w::file(ui, &mut self.brand_kit, ("JSON", &["json"]), "brand kit"); ui.end_row();
            w::label(ui, "Output folder", ""); w::folder(ui, &mut self.out, "default: social/out"); ui.end_row();
        });
    }

    fn args(&self) -> Result<Vec<String>, String> {
        if self.input.trim().is_empty() { return Err("choose an input video".into()); }
        if !Path::new(self.input.trim()).exists() { return Err(format!("not found: {}", self.input)); }
        let mut a = vec!["--input".into(), self.input.trim().into()];
        for p in filled(&self.presets) { a.extend(["--preset".into(), p]); }
        opt(&mut a, "--mode", &self.mode);
        opt(&mut a, "--captions", &self.captions);
        opt(&mut a, "--title", &self.title);
        opt(&mut a, "--brand-kit", &self.brand_kit);
        opt(&mut a, "--out", &self.out);
        Ok(a)
    }

    fn needs(&self, _llm: &Llm) -> Needs { Needs::default() }
    fn out_dir(&self, root: &Path) -> PathBuf { out_or(&self.out, root.join("social").join("out")) }
    fn drop_files(&mut self, files: Vec<PathBuf>) { if let Some(f)=files.into_iter().next() { self.input=f.display().to_string(); } }
}

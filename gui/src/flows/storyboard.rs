use std::path::{Path, PathBuf};

use eframe::egui;
use serde::{Deserialize, Serialize};

use super::widgets as w;
use super::{Flow, Llm, Needs, opt, out_or};

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Storyboard {
    input: String,
    title: String,
    out: String,
}

impl Flow for Storyboard {
    fn title(&self) -> &'static str { "Storyboard / Shotlist" }
    fn blurb(&self) -> &'static str { "Turn a script/topic into a scene-by-scene storyboard JSON and contact sheet PNG." }
    fn script(&self) -> &'static str { "workflows/storyboard/make_storyboard.py" }
    fn ui(&mut self, ui: &mut egui::Ui, _root: &Path) {
        w::form(ui, "storyboard", |ui| {
            w::label(ui, "Script/text", "file path or inline text file"); w::file(ui, &mut self.input, ("Text", &["txt","md","json"]), "script"); ui.end_row();
            w::label(ui, "Title", ""); ui.text_edit_singleline(&mut self.title); ui.end_row();
            w::label(ui, "Output folder", ""); w::folder(ui, &mut self.out, "default: storyboard/out"); ui.end_row();
        });
    }
    fn args(&self) -> Result<Vec<String>, String> {
        if self.input.trim().is_empty() { return Err("provide script file/text".into()); }
        let mut a = vec!["--input".into(), self.input.trim().into()];
        opt(&mut a, "--title", &self.title);
        opt(&mut a, "--out", &self.out);
        Ok(a)
    }
    fn needs(&self, _llm: &Llm) -> Needs { Needs::default() }
    fn out_dir(&self, root: &Path) -> PathBuf { out_or(&self.out, root.join("storyboard").join("out")) }
    fn drop_files(&mut self, files: Vec<PathBuf>) { if let Some(f)=files.into_iter().next() { self.input=f.display().to_string(); } }
}

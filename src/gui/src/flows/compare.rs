use std::path::{Path, PathBuf};

use eframe::egui;
use serde::{Deserialize, Serialize};

use super::widgets as w;
use super::{Flow, Llm, Needs, opt, out_or};

const VIDEO: (&str, &[&str]) = ("Video", &["mp4","mov","mkv","webm","avi"]);

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Compare {
    a: String,
    b: String,
    mode: String,
    label_a: String,
    label_b: String,
    audio: String,
    out: String,
}

impl Default for Compare {
    fn default() -> Self { Self { a: String::new(), b: String::new(), mode: "hstack".into(), label_a: "A".into(), label_b: "B".into(), audio: "a".into(), out: String::new() } }
}

impl Flow for Compare {
    fn title(&self) -> &'static str { "Video Compare" }
    fn blurb(&self) -> &'static str { "Compare two videos side-by-side or stacked with labels and audio selection." }
    fn script(&self) -> &'static str { "workflows/compare/make_compare.py" }
    fn rust_tool(&self) -> Option<&'static str> { Some("compare") }

    fn ui(&mut self, ui: &mut egui::Ui, _root: &Path) {
        w::form(ui, "compare", |ui| {
            w::label(ui, "Video A", ""); w::file(ui, &mut self.a, VIDEO, "video A"); ui.end_row();
            w::label(ui, "Video B", ""); w::file(ui, &mut self.b, VIDEO, "video B"); ui.end_row();
            w::label(ui, "Mode", ""); w::choice(ui, "cmp-mode", &mut self.mode, &[("hstack","Side by side"),("vstack","Stacked")]); ui.end_row();
            w::label(ui, "Labels", "A / B"); ui.horizontal(|ui| { ui.text_edit_singleline(&mut self.label_a); ui.text_edit_singleline(&mut self.label_b); }); ui.end_row();
            w::label(ui, "Audio", ""); w::choice(ui, "cmp-audio", &mut self.audio, &[("a","A"),("b","B"),("none","None")]); ui.end_row();
            w::label(ui, "Output folder", ""); w::folder(ui, &mut self.out, "default: compare/out"); ui.end_row();
        });
    }

    fn args(&self) -> Result<Vec<String>, String> {
        if self.a.trim().is_empty() || self.b.trim().is_empty() { return Err("choose both videos".into()); }
        for p in [&self.a,&self.b] { if !Path::new(p.trim()).exists() { return Err(format!("not found: {}", p)); } }
        let mut a = vec!["--a".into(), self.a.trim().into(), "--b".into(), self.b.trim().into()];
        opt(&mut a, "--mode", &self.mode);
        opt(&mut a, "--label-a", &self.label_a);
        opt(&mut a, "--label-b", &self.label_b);
        opt(&mut a, "--audio", &self.audio);
        opt(&mut a, "--out", &self.out);
        Ok(a)
    }

    fn needs(&self, _llm: &Llm) -> Needs { Needs::default() }
    fn out_dir(&self, root: &Path) -> PathBuf { out_or(&self.out, root.join("compare").join("out")) }
    fn drop_files(&mut self, files: Vec<PathBuf>) {
        let mut it = files.into_iter();
        if self.a.trim().is_empty() && let Some(f)=it.next() { self.a=f.display().to_string(); }
        if self.b.trim().is_empty() && let Some(f)=it.next() { self.b=f.display().to_string(); }
    }
}

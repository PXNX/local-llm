use std::path::{Path, PathBuf};
use eframe::egui;
use serde::{Deserialize, Serialize};
use super::widgets as w;
use super::{Flow, Llm, Needs, opt, out_or};
const VIDEO: (&str, &[&str]) = ("Video", &["mp4","mov","mkv","webm","avi"]);

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Trim {
    input: String, start: String, end: String, duration: String, mode: String, out: String,
}
impl Default for Trim {
    fn default() -> Self { Self { input:String::new(), start:"0".into(), end:String::new(), duration:String::new(), mode:"accurate".into(), out:String::new() } }
}
impl Flow for Trim {
    fn title(&self) -> &'static str { "Edit: Trim/Cut" }
    fn blurb(&self) -> &'static str { "Cut a video by start/end or duration. Fast mode stream-copies; accurate mode re-encodes." }
    fn script(&self) -> &'static str { "workflows/trim/trim_video.py" }
    fn rust_tool(&self) -> Option<&'static str> { Some("trim") }
    fn ui(&mut self, ui: &mut egui::Ui, _root: &Path) {
        w::form(ui, "trim", |ui| {
            w::label(ui, "Input video", ""); w::file(ui, &mut self.input, VIDEO, "video"); ui.end_row();
            w::label(ui, "Start", "sec or HH:MM:SS"); ui.text_edit_singleline(&mut self.start); ui.end_row();
            w::label(ui, "End", "leave empty to use duration"); ui.text_edit_singleline(&mut self.end); ui.end_row();
            w::label(ui, "Duration", "alternative to end"); ui.text_edit_singleline(&mut self.duration); ui.end_row();
            w::label(ui, "Mode", "accurate = frame-precise"); w::choice(ui, "trim-mode", &mut self.mode, &[("accurate","Accurate"),("fast","Fast copy")]); ui.end_row();
            w::label(ui, "Output folder", ""); w::folder(ui, &mut self.out, "default: workflows/trim/out"); ui.end_row();
        });
    }
    fn args(&self) -> Result<Vec<String>, String> {
        if self.input.trim().is_empty() { return Err("choose input video".into()); }
        if !Path::new(self.input.trim()).exists() { return Err(format!("not found: {}", self.input)); }
        let mut a = vec!["--input".into(), self.input.trim().into()];
        opt(&mut a, "--start", &self.start); opt(&mut a, "--end", &self.end); opt(&mut a, "--duration", &self.duration);
        opt(&mut a, "--mode", &self.mode); opt(&mut a, "--out", &self.out); Ok(a)
    }
    fn needs(&self, _llm: &Llm) -> Needs { Needs::default() }
    fn out_dir(&self, root: &Path) -> PathBuf { out_or(&self.out, root.join("workflows").join("trim").join("out")) }
    fn drop_files(&mut self, files: Vec<PathBuf>) { if let Some(f)=files.into_iter().next() { self.input=f.display().to_string(); } }
}

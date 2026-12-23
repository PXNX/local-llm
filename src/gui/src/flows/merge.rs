use std::path::{Path, PathBuf};
use eframe::egui;
use serde::{Deserialize, Serialize};
use super::widgets as w;
use super::{Flow, Llm, Needs, each, filled, flag, opt, out_or};
const VIDEO: (&str, &[&str]) = ("Video", &["mp4","mov","mkv","webm","avi"]);

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Merge {
    inputs: Vec<String>, reencode: bool, out: String,
}
impl Flow for Merge {
    fn title(&self) -> &'static str { "Edit: Merge/Concat" }
    fn blurb(&self) -> &'static str { "Join multiple videos in order. Re-encode for mixed formats/resolutions." }
    fn script(&self) -> &'static str { "workflows/merge/merge_videos.py" }
    fn rust_tool(&self) -> Option<&'static str> { Some("merge") }
    fn ui(&mut self, ui: &mut egui::Ui, _root: &Path) {
        w::form(ui, "merge", |ui| {
            w::label(ui, "Videos", "in order"); w::list(ui, "merge-inputs", &mut self.inputs, "video file", Some(VIDEO), false); ui.end_row();
            w::label(ui, "Re-encode", "for mixed formats"); ui.checkbox(&mut self.reencode, "normalize and re-encode"); ui.end_row();
            w::label(ui, "Output folder", ""); w::folder(ui, &mut self.out, "default: merge/out"); ui.end_row();
        });
    }
    fn args(&self) -> Result<Vec<String>, String> {
        let ins = filled(&self.inputs);
        if ins.len() < 2 { return Err("add at least 2 videos".into()); }
        let mut a = Vec::new(); each(&mut a, "--input", &ins); flag(&mut a, "--reencode", self.reencode); opt(&mut a, "--out", &self.out); Ok(a)
    }
    fn needs(&self, _llm: &Llm) -> Needs { Needs::default() }
    fn out_dir(&self, root: &Path) -> PathBuf { out_or(&self.out, root.join("merge").join("out")) }
    fn drop_files(&mut self, files: Vec<PathBuf>) { self.inputs.extend(files.into_iter().map(|f| f.display().to_string())); }
}

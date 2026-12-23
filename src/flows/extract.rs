use std::path::{Path, PathBuf};

use eframe::egui;
use serde::{Deserialize, Serialize};

use super::widgets as w;
use super::{Flow, Llm, Needs, flag, num, opt, out_or};

const VIDEO: (&str, &[&str]) = ("Video", &["mp4","mov","mkv","webm","avi"]);

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Extract {
    input: String,
    mode: String,
    fps: f32,
    every: f32,
    scene_threshold: f32,
    max_frames: u32,
    contact_sheet: bool,
    cols: u32,
    out: String,
}

impl Default for Extract {
    fn default() -> Self { Self { input: String::new(), mode: "every".into(), fps: 1.0, every: 2.0, scene_threshold: 0.3, max_frames: 200, contact_sheet: true, cols: 4, out: String::new() } }
}

impl Flow for Extract {
    fn title(&self) -> &'static str { "Frame Extractor" }
    fn blurb(&self) -> &'static str { "Extract frames from video by fps/interval/scene and optionally build a contact sheet." }
    fn script(&self) -> &'static str { "workflows/extract/extract_frames.py" }
    fn rust_tool(&self) -> Option<&'static str> { Some("extract") }

    fn ui(&mut self, ui: &mut egui::Ui, _root: &Path) {
        w::form(ui, "extract", |ui| {
            w::label(ui, "Input video", ""); w::file(ui, &mut self.input, VIDEO, "video"); ui.end_row();
            w::label(ui, "Mode", ""); w::choice(ui, "ext-mode", &mut self.mode, &[("every","Every N seconds"),("fps","FPS"),("scene","Scene changes")]); ui.end_row();
            w::label(ui, "FPS", "for fps mode"); ui.add(egui::DragValue::new(&mut self.fps).range(0.1..=30.0).speed(0.1)); ui.end_row();
            w::label(ui, "Every (s)", "for every mode"); ui.add(egui::DragValue::new(&mut self.every).range(0.1..=600.0).speed(0.1)); ui.end_row();
            w::label(ui, "Scene threshold", "for scene mode"); ui.add(egui::Slider::new(&mut self.scene_threshold, 0.05..=0.8)); ui.end_row();
            w::label(ui, "Max frames", ""); ui.add(egui::DragValue::new(&mut self.max_frames).range(1..=2000)); ui.end_row();
            w::label(ui, "Contact sheet", ""); ui.checkbox(&mut self.contact_sheet, "build contact sheet"); ui.end_row();
            w::label(ui, "Columns", ""); ui.add(egui::DragValue::new(&mut self.cols).range(1..=12)); ui.end_row();
            w::label(ui, "Output folder", ""); w::folder(ui, &mut self.out, "default: extract/out"); ui.end_row();
        });
    }

    fn args(&self) -> Result<Vec<String>, String> {
        if self.input.trim().is_empty() { return Err("choose input video".into()); }
        if !Path::new(self.input.trim()).exists() { return Err(format!("not found: {}", self.input)); }
        let mut a = vec!["--input".into(), self.input.trim().into()];
        opt(&mut a, "--mode", &self.mode);
        if (self.fps - 1.0).abs() > 0.001 { a.extend(["--fps".into(), format!("{:.2}", self.fps)]); }
        if (self.every - 2.0).abs() > 0.001 { a.extend(["--every".into(), format!("{:.2}", self.every)]); }
        if (self.scene_threshold - 0.3).abs() > 0.001 { a.extend(["--scene-threshold".into(), format!("{:.2}", self.scene_threshold)]); }
        if self.max_frames != 200 { num(&mut a, "--max-frames", self.max_frames, 200); }
        flag(&mut a, "--contact-sheet", self.contact_sheet);
        if self.cols != 4 { num(&mut a, "--cols", self.cols, 4); }
        opt(&mut a, "--out", &self.out);
        Ok(a)
    }

    fn needs(&self, _llm: &Llm) -> Needs { Needs::default() }
    fn out_dir(&self, root: &Path) -> PathBuf { out_or(&self.out, root.join("extract").join("out")) }
    fn drop_files(&mut self, files: Vec<PathBuf>) { if let Some(f)=files.into_iter().next() { self.input=f.display().to_string(); } }
}

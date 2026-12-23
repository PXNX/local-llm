use std::path::{Path, PathBuf};

use eframe::egui;
use serde::{Deserialize, Serialize};

use super::widgets as w;
use super::{Flow, Llm, Needs, each, filled, num, opt, out_or};

const IMG: (&str, &[&str]) = ("Images/folders", &["png","jpg","jpeg","webp","bmp"]);
const AUDIO: (&str, &[&str]) = ("Audio", &["mp3","wav","m4a","flac","ogg"]);

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Slideshow {
    inputs: Vec<String>,
    audio: String,
    duration: f32,
    fps: u32,
    width: u32,
    height: u32,
    fit: String,
    out: String,
}

impl Default for Slideshow {
    fn default() -> Self { Self { inputs: Vec::new(), audio: String::new(), duration: 3.0, fps: 30, width: 1920, height: 1080, fit: "contain".into(), out: String::new() } }
}

impl Flow for Slideshow {
    fn title(&self) -> &'static str { "Slideshow Maker" }
    fn blurb(&self) -> &'static str { "Turn images into a video slideshow with optional music, timing, resolution, and fit mode." }
    fn script(&self) -> &'static str { "workflows/slideshow/make_slideshow.py" }
    fn rust_tool(&self) -> Option<&'static str> { Some("slideshow") }

    fn ui(&mut self, ui: &mut egui::Ui, _root: &Path) {
        w::form(ui, "slideshow", |ui| {
            w::label(ui, "Images/folders", "images or folders with images"); w::list(ui, "slide-inputs", &mut self.inputs, "image or folder", Some(IMG), true); ui.end_row();
            w::label(ui, "Audio", "optional music"); w::file(ui, &mut self.audio, AUDIO, "audio"); ui.end_row();
            w::label(ui, "Seconds/image", ""); ui.add(egui::DragValue::new(&mut self.duration).range(0.2..=30.0).speed(0.1)); ui.end_row();
            w::label(ui, "FPS", ""); ui.add(egui::DragValue::new(&mut self.fps).range(1..=60)); ui.end_row();
            w::label(ui, "Size", "width x height"); ui.horizontal(|ui| { ui.add(egui::DragValue::new(&mut self.width).range(320..=4096)); ui.label("x"); ui.add(egui::DragValue::new(&mut self.height).range(240..=4096)); }); ui.end_row();
            w::label(ui, "Fit", "contain pads, cover crops"); w::choice(ui, "slide-fit", &mut self.fit, &[("contain","Contain"),("cover","Cover")]); ui.end_row();
            w::label(ui, "Output folder", ""); w::folder(ui, &mut self.out, "default: slideshow/out"); ui.end_row();
        });
    }

    fn args(&self) -> Result<Vec<String>, String> {
        let ins = filled(&self.inputs);
        if ins.is_empty() { return Err("add at least one image or folder".into()); }
        let mut a = Vec::new();
        each(&mut a, "--input", &ins);
        opt(&mut a, "--audio", &self.audio);
        if (self.duration - 3.0).abs() > 0.001 { a.extend(["--duration".into(), format!("{:.2}", self.duration)]); }
        if self.fps != 30 { num(&mut a, "--fps", self.fps, 30); }
        if self.width != 1920 { num(&mut a, "--width", self.width, 1920); }
        if self.height != 1080 { num(&mut a, "--height", self.height, 1080); }
        opt(&mut a, "--fit", &self.fit);
        opt(&mut a, "--out", &self.out);
        Ok(a)
    }

    fn needs(&self, _llm: &Llm) -> Needs { Needs::default() }
    fn out_dir(&self, root: &Path) -> PathBuf { out_or(&self.out, root.join("slideshow").join("out")) }
    fn drop_files(&mut self, files: Vec<PathBuf>) { self.inputs.extend(files.into_iter().map(|f| f.display().to_string())); }
}

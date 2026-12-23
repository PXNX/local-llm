use std::path::{Path, PathBuf};
use eframe::egui;
use serde::{Deserialize, Serialize};
use super::widgets as w;
use super::{Flow, Llm, Needs, flag, opt, out_or};
const VIDEO: (&str, &[&str]) = ("Video", &["mp4","mov","mkv","webm","avi"]);

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Adjust {
    input: String, brightness: f32, contrast: f32, saturation: f32, gamma: f32, vignette: bool, grayscale: bool, fade_in: f32, fade_out: f32, out: String,
}
impl Default for Adjust {
    fn default() -> Self { Self { input:String::new(), brightness:0.0, contrast:1.0, saturation:1.0, gamma:1.0, vignette:false, grayscale:false, fade_in:0.0, fade_out:0.0, out:String::new() } }
}
impl Flow for Adjust {
    fn title(&self) -> &'static str { "Edit: Color/Filters" }
    fn blurb(&self) -> &'static str { "Adjust brightness, contrast, saturation, gamma, fades, vignette, and grayscale." }
    fn script(&self) -> &'static str { "workflows/adjust/adjust_video.py" }
    fn rust_tool(&self) -> Option<&'static str> { Some("adjust") }
    fn ui(&mut self, ui: &mut egui::Ui, _root: &Path) {
        w::form(ui, "adjust", |ui| {
            w::label(ui, "Input video", ""); w::file(ui, &mut self.input, VIDEO, "video"); ui.end_row();
            w::label(ui, "Brightness", "-1..1"); ui.add(egui::Slider::new(&mut self.brightness, -1.0..=1.0)); ui.end_row();
            w::label(ui, "Contrast", "0..3"); ui.add(egui::Slider::new(&mut self.contrast, 0.0..=3.0)); ui.end_row();
            w::label(ui, "Saturation", "0..3"); ui.add(egui::Slider::new(&mut self.saturation, 0.0..=3.0)); ui.end_row();
            w::label(ui, "Gamma", "0.1..10"); ui.add(egui::Slider::new(&mut self.gamma, 0.1..=10.0)); ui.end_row();
            w::label(ui, "Effects", ""); ui.horizontal(|ui| { ui.checkbox(&mut self.vignette, "vignette"); ui.checkbox(&mut self.grayscale, "grayscale"); }); ui.end_row();
            w::label(ui, "Fade in/out (s)", ""); ui.horizontal(|ui| { ui.add(egui::DragValue::new(&mut self.fade_in).range(0.0..=30.0).speed(0.1)); ui.add(egui::DragValue::new(&mut self.fade_out).range(0.0..=30.0).speed(0.1)); }); ui.end_row();
            w::label(ui, "Output folder", ""); w::folder(ui, &mut self.out, "default: adjust/out"); ui.end_row();
        });
    }
    fn args(&self) -> Result<Vec<String>, String> {
        if self.input.trim().is_empty() { return Err("choose input video".into()); }
        let mut a = vec!["--input".into(), self.input.trim().into()];
        if self.brightness.abs()>0.001 { a.extend(["--brightness".into(), format!("{:.3}",self.brightness)]); }
        if (self.contrast-1.0).abs()>0.001 { a.extend(["--contrast".into(), format!("{:.3}",self.contrast)]); }
        if (self.saturation-1.0).abs()>0.001 { a.extend(["--saturation".into(), format!("{:.3}",self.saturation)]); }
        if (self.gamma-1.0).abs()>0.001 { a.extend(["--gamma".into(), format!("{:.3}",self.gamma)]); }
        flag(&mut a,"--vignette",self.vignette); flag(&mut a,"--grayscale",self.grayscale);
        if self.fade_in>0.0 { a.extend(["--fade-in".into(), format!("{:.3}",self.fade_in)]); }
        if self.fade_out>0.0 { a.extend(["--fade-out".into(), format!("{:.3}",self.fade_out)]); }
        opt(&mut a,"--out",&self.out); Ok(a)
    }
    fn needs(&self, _llm: &Llm) -> Needs { Needs::default() }
    fn out_dir(&self, root: &Path) -> PathBuf { out_or(&self.out, root.join("adjust").join("out")) }
    fn drop_files(&mut self, files: Vec<PathBuf>) { if let Some(f)=files.into_iter().next() { self.input=f.display().to_string(); } }
}

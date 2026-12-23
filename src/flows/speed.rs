use std::path::{Path, PathBuf};
use eframe::egui;
use serde::{Deserialize, Serialize};
use super::widgets as w;
use super::{Flow, Llm, Needs, flag, opt, out_or};
const VIDEO: (&str, &[&str]) = ("Video", &["mp4","mov","mkv","webm","avi"]);

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Speed {
    input: String, speed: f32, reverse: bool, boomerang: bool, mute: bool, out: String,
}
impl Default for Speed {
    fn default() -> Self { Self { input:String::new(), speed:1.0, reverse:false, boomerang:false, mute:false, out:String::new() } }
}
impl Flow for Speed {
    fn title(&self) -> &'static str { "Edit: Speed/Reverse" }
    fn blurb(&self) -> &'static str { "Change speed, reverse, or make a boomerang clip." }
    fn script(&self) -> &'static str { "workflows/speed/speed_video.py" }
    fn rust_tool(&self) -> Option<&'static str> { Some("speed") }
    fn ui(&mut self, ui: &mut egui::Ui, _root: &Path) {
        w::form(ui, "speed", |ui| {
            w::label(ui, "Input video", ""); w::file(ui, &mut self.input, VIDEO, "video"); ui.end_row();
            w::label(ui, "Speed", "1.0 = normal"); ui.add(egui::DragValue::new(&mut self.speed).range(0.1..=8.0).speed(0.05)); ui.end_row();
            w::label(ui, "Options", ""); ui.horizontal(|ui| { ui.checkbox(&mut self.reverse, "reverse"); ui.checkbox(&mut self.boomerang, "boomerang"); ui.checkbox(&mut self.mute, "mute"); }); ui.end_row();
            w::label(ui, "Output folder", ""); w::folder(ui, &mut self.out, "default: speed/out"); ui.end_row();
        });
    }
    fn args(&self) -> Result<Vec<String>, String> {
        if self.input.trim().is_empty() { return Err("choose input video".into()); }
        let mut a = vec!["--input".into(), self.input.trim().into()];
        if (self.speed-1.0).abs()>0.001 { a.extend(["--speed".into(), format!("{:.3}", self.speed)]); }
        flag(&mut a,"--reverse",self.reverse); flag(&mut a,"--boomerang",self.boomerang); flag(&mut a,"--mute",self.mute);
        opt(&mut a,"--out",&self.out); Ok(a)
    }
    fn needs(&self, _llm: &Llm) -> Needs { Needs::default() }
    fn out_dir(&self, root: &Path) -> PathBuf { out_or(&self.out, root.join("speed").join("out")) }
    fn drop_files(&mut self, files: Vec<PathBuf>) { if let Some(f)=files.into_iter().next() { self.input=f.display().to_string(); } }
}

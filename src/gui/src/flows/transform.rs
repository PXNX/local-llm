use std::path::{Path, PathBuf};
use eframe::egui;
use serde::{Deserialize, Serialize};
use super::widgets as w;
use super::{Flow, Llm, Needs, flag, num, opt, out_or};
const VIDEO: (&str, &[&str]) = ("Video", &["mp4","mov","mkv","webm","avi"]);

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Transform {
    input: String, width: u32, height: u32, fit: String, rotate: String, flip_h: bool, flip_v: bool, crop: String, out: String,
}
impl Default for Transform {
    fn default() -> Self { Self { input:String::new(), width:0, height:0, fit:"contain".into(), rotate:"0".into(), flip_h:false, flip_v:false, crop:String::new(), out:String::new() } }
}
impl Flow for Transform {
    fn title(&self) -> &'static str { "Edit: Transform" }
    fn blurb(&self) -> &'static str { "Resize, crop, rotate, flip, and pad video." }
    fn script(&self) -> &'static str { "workflows/transform/transform_video.py" }
    fn rust_tool(&self) -> Option<&'static str> { Some("transform") }
    fn ui(&mut self, ui: &mut egui::Ui, _root: &Path) {
        w::form(ui, "transform", |ui| {
            w::label(ui, "Input video", ""); w::file(ui, &mut self.input, VIDEO, "video"); ui.end_row();
            w::label(ui, "Size", "0 keeps aspect"); ui.horizontal(|ui| { ui.add(egui::DragValue::new(&mut self.width).range(0..=4096)); ui.label("x"); ui.add(egui::DragValue::new(&mut self.height).range(0..=4096)); }); ui.end_row();
            w::label(ui, "Fit", ""); w::choice(ui, "tr-fit", &mut self.fit, &[("contain","Contain"),("cover","Cover"),("stretch","Stretch")]); ui.end_row();
            w::label(ui, "Rotate", ""); w::choice(ui, "tr-rot", &mut self.rotate, &[("0","0°"),("90","90°"),("180","180°"),("270","270°")]); ui.end_row();
            w::label(ui, "Flip", ""); ui.horizontal(|ui| { ui.checkbox(&mut self.flip_h, "horizontal"); ui.checkbox(&mut self.flip_v, "vertical"); }); ui.end_row();
            w::label(ui, "Crop", "w:h:x:y"); ui.text_edit_singleline(&mut self.crop); ui.end_row();
            w::label(ui, "Output folder", ""); w::folder(ui, &mut self.out, "default: transform/out"); ui.end_row();
        });
    }
    fn args(&self) -> Result<Vec<String>, String> {
        if self.input.trim().is_empty() { return Err("choose input video".into()); }
        let mut a = vec!["--input".into(), self.input.trim().into()];
        if self.width>0 { num(&mut a,"--width",self.width,0); }
        if self.height>0 { num(&mut a,"--height",self.height,0); }
        opt(&mut a,"--fit",&self.fit); opt(&mut a,"--rotate",&self.rotate); flag(&mut a,"--flip-h",self.flip_h); flag(&mut a,"--flip-v",self.flip_v);
        opt(&mut a,"--crop",&self.crop); opt(&mut a,"--out",&self.out); Ok(a)
    }
    fn needs(&self, _llm: &Llm) -> Needs { Needs::default() }
    fn out_dir(&self, root: &Path) -> PathBuf { out_or(&self.out, root.join("transform").join("out")) }
    fn drop_files(&mut self, files: Vec<PathBuf>) { if let Some(f)=files.into_iter().next() { self.input=f.display().to_string(); } }
}

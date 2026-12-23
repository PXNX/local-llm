use std::path::{Path, PathBuf};
use eframe::egui;
use serde::{Deserialize, Serialize};
use super::widgets as w;
use super::{Flow, Llm, Needs, flag, num, opt, out_or};
const VIDEO: (&str, &[&str]) = ("Video", &["mp4","mov","mkv","webm","avi"]);
const IMG: (&str, &[&str]) = ("Image", &["png","jpg","jpeg","webp"]);

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Overlay {
    input: String, text: String, font_size: u32, font_color: String, text_x: String, text_y: String, box_bg: bool,
    image: String, image_x: String, image_y: String, image_scale: f32, image_opacity: f32, out: String,
}
impl Default for Overlay {
    fn default() -> Self { Self { input:String::new(), text:String::new(), font_size:48, font_color:"white".into(), text_x:"(w-text_w)/2".into(), text_y:"h-th-40".into(), box_bg:false, image:String::new(), image_x:"W-w-20".into(), image_y:"H-h-20".into(), image_scale:1.0, image_opacity:1.0, out:String::new() } }
}
impl Flow for Overlay {
    fn title(&self) -> &'static str { "Edit: Text/Overlay" }
    fn blurb(&self) -> &'static str { "Add text, logo, or image overlay/watermark to a video." }
    fn script(&self) -> &'static str { "workflows/overlay/overlay_video.py" }
    fn rust_tool(&self) -> Option<&'static str> { Some("overlay") }
    fn ui(&mut self, ui: &mut egui::Ui, _root: &Path) {
        w::form(ui, "overlay", |ui| {
            w::label(ui, "Input video", ""); w::file(ui, &mut self.input, VIDEO, "video"); ui.end_row();
            w::label(ui, "Text", "overlay text"); ui.text_edit_singleline(&mut self.text); ui.end_row();
            w::label(ui, "Font", "size/color"); ui.horizontal(|ui| { ui.add(egui::DragValue::new(&mut self.font_size).range(8..=200)); ui.text_edit_singleline(&mut self.font_color); }); ui.end_row();
            w::label(ui, "Text pos", "x / y"); ui.horizontal(|ui| { ui.text_edit_singleline(&mut self.text_x); ui.text_edit_singleline(&mut self.text_y); }); ui.end_row();
            w::label(ui, "Text box", ""); ui.checkbox(&mut self.box_bg, "background box"); ui.end_row();
            w::label(ui, "Image/logo", "optional"); w::file(ui, &mut self.image, IMG, "overlay image"); ui.end_row();
            w::label(ui, "Image pos", "x / y"); ui.horizontal(|ui| { ui.text_edit_singleline(&mut self.image_x); ui.text_edit_singleline(&mut self.image_y); }); ui.end_row();
            w::label(ui, "Image scale/opacity", ""); ui.horizontal(|ui| { ui.add(egui::DragValue::new(&mut self.image_scale).range(0.05..=10.0).speed(0.05)); ui.add(egui::DragValue::new(&mut self.image_opacity).range(0.0..=1.0).speed(0.01)); }); ui.end_row();
            w::label(ui, "Output folder", ""); w::folder(ui, &mut self.out, "default: overlay/out"); ui.end_row();
        });
    }
    fn args(&self) -> Result<Vec<String>, String> {
        if self.input.trim().is_empty() { return Err("choose input video".into()); }
        if self.text.trim().is_empty() && self.image.trim().is_empty() { return Err("provide text or image overlay".into()); }
        let mut a = vec!["--input".into(), self.input.trim().into()];
        opt(&mut a,"--text",&self.text); if self.font_size!=48 { num(&mut a,"--font-size",self.font_size,48); }
        opt(&mut a,"--font-color",&self.font_color); opt(&mut a,"--text-x",&self.text_x); opt(&mut a,"--text-y",&self.text_y);
        flag(&mut a,"--box",self.box_bg); opt(&mut a,"--image",&self.image); opt(&mut a,"--image-x",&self.image_x); opt(&mut a,"--image-y",&self.image_y);
        if (self.image_scale-1.0).abs()>0.001 { a.extend(["--image-scale".into(), format!("{:.3}",self.image_scale)]); }
        if (self.image_opacity-1.0).abs()>0.001 { a.extend(["--image-opacity".into(), format!("{:.3}",self.image_opacity)]); }
        opt(&mut a,"--out",&self.out); Ok(a)
    }
    fn needs(&self, _llm: &Llm) -> Needs { Needs::default() }
    fn out_dir(&self, root: &Path) -> PathBuf { out_or(&self.out, root.join("overlay").join("out")) }
    fn drop_files(&mut self, files: Vec<PathBuf>) { if let Some(f)=files.into_iter().next() { self.input=f.display().to_string(); } }
}

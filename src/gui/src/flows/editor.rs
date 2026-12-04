use std::path::{Path, PathBuf};
use eframe::egui;
use serde::{Deserialize, Serialize};
use super::widgets as w;
use super::{Flow, Llm, Needs, flag, num, opt, out_or};
const VIDEO: (&str, &[&str]) = ("Video", &["mp4","mov","mkv","webm","avi"]);
const IMG: (&str, &[&str]) = ("Image", &["png","jpg","jpeg","webp"]);
const AUDIO: (&str, &[&str]) = ("Audio", &["mp3","wav","m4a","flac","aac","ogg"]);

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Editor {
    pub mode: String,
    input: String,
    start: String, end: String, duration: String,
    speed: f32, reverse: bool,
    width: u32, height: u32, fit: String, rotate: String, flip_h: bool, flip_v: bool,
    brightness: f32, contrast: f32, saturation: f32, gamma: f32, grayscale: bool, vignette: bool, fade_in: f32, fade_out: f32,
    text: String, font_size: u32, font_color: String, image: String,
    audio: String, audio_mode: String, volume: f32, audio_volume: f32, normalize: bool,
    crf: u32, preset: String, out: String,
}
impl Default for Editor {
    fn default() -> Self { Self { mode:"assisted".into(), input:String::new(), start:String::new(), end:String::new(), duration:String::new(), speed:1.0, reverse:false, width:0,height:0, fit:"contain".into(), rotate:"0".into(), flip_h:false, flip_v:false, brightness:0.0, contrast:1.0, saturation:1.0, gamma:1.0, grayscale:false, vignette:false, fade_in:0.0, fade_out:0.0, text:String::new(), font_size:48, font_color:"white".into(), image:String::new(), audio:String::new(), audio_mode:"keep".into(), volume:1.0, audio_volume:1.0, normalize:false, crf:18, preset:"medium".into(), out:String::new() } }
}
impl Flow for Editor {
    fn title(&self) -> &'static str { "Video Editor" }
    fn blurb(&self) -> &'static str { "All-in-one edit: trim, speed, transform, color, overlay, audio, and export in one render." }
    fn script(&self) -> &'static str { "workflows/editor/edit_video.py" }
    fn ui(&mut self, ui: &mut egui::Ui, _root: &Path) {
        w::form(ui, "editor", |ui| {
            w::label(ui, "Editing mode", "how much AI/control");
            w::choice(ui, "ed-mode", &mut self.mode, &[("approval","Edit approval mode"),("auto","Fully automatic"),("assisted","Assisted AI + manual")]);
            ui.end_row();
            w::label(ui, "Mode behavior", "");
            ui.label(match self.mode.as_str() { "auto" => "AI applies suggested edits and exports automatically.", "approval" => "AI prepares edits; review settings before running export.", _ => "Manual editing with AI tools available in the suite." });
            ui.end_row();
            w::label(ui, "Input video", "source clip"); w::file(ui, &mut self.input, VIDEO, "video"); ui.end_row();
            w::label(ui, "Trim start/end/dur", "sec or HH:MM:SS"); ui.horizontal(|ui| { ui.add(egui::TextEdit::singleline(&mut self.start).desired_width(70.0)); ui.add(egui::TextEdit::singleline(&mut self.end).desired_width(70.0)); ui.add(egui::TextEdit::singleline(&mut self.duration).desired_width(70.0)); }); ui.end_row();
            w::label(ui, "Speed / Reverse", ""); ui.horizontal(|ui| { ui.add(egui::DragValue::new(&mut self.speed).range(0.1..=8.0).speed(0.05)); ui.checkbox(&mut self.reverse, "reverse"); }); ui.end_row();
            w::label(ui, "Size / Fit", "0 keeps aspect"); ui.horizontal(|ui| { ui.add(egui::DragValue::new(&mut self.width).range(0..=4096)); ui.label("x"); ui.add(egui::DragValue::new(&mut self.height).range(0..=4096)); w::choice(ui, "ed-fit", &mut self.fit, &[("contain","Contain"),("cover","Cover"),("stretch","Stretch")]); }); ui.end_row();
            w::label(ui, "Rotate / Flip", ""); ui.horizontal(|ui| { w::choice(ui, "ed-rot", &mut self.rotate, &[("0","0°"),("90","90°"),("180","180°"),("270","270°")]); ui.checkbox(&mut self.flip_h, "H"); ui.checkbox(&mut self.flip_v, "V"); }); ui.end_row();
            w::label(ui, "Brightness/Contrast", ""); ui.horizontal(|ui| { ui.add(egui::Slider::new(&mut self.brightness, -1.0..=1.0)); ui.add(egui::Slider::new(&mut self.contrast, 0.0..=3.0)); }); ui.end_row();
            w::label(ui, "Saturation/Gamma", ""); ui.horizontal(|ui| { ui.add(egui::Slider::new(&mut self.saturation, 0.0..=3.0)); ui.add(egui::Slider::new(&mut self.gamma, 0.1..=3.0)); }); ui.end_row();
            w::label(ui, "FX / Fades", ""); ui.horizontal(|ui| { ui.checkbox(&mut self.grayscale, "gray"); ui.checkbox(&mut self.vignette, "vignette"); ui.label("in"); ui.add(egui::DragValue::new(&mut self.fade_in).range(0.0..=30.0).speed(0.1)); ui.label("out"); ui.add(egui::DragValue::new(&mut self.fade_out).range(0.0..=30.0).speed(0.1)); }); ui.end_row();
            w::label(ui, "Text overlay", "text / size / color"); ui.horizontal(|ui| { ui.add(egui::TextEdit::singleline(&mut self.text).desired_width(180.0)); ui.add(egui::DragValue::new(&mut self.font_size).range(8..=200)); ui.add(egui::TextEdit::singleline(&mut self.font_color).desired_width(70.0)); }); ui.end_row();
            w::label(ui, "Image overlay", "logo/watermark"); w::file(ui, &mut self.image, IMG, "image"); ui.end_row();
            w::label(ui, "Audio mode", ""); w::choice(ui, "ed-aud", &mut self.audio_mode, &[("keep","Keep original"),("replace","Replace"),("mix","Mix"),("mute","Mute")]); ui.end_row();
            w::label(ui, "Audio file", "replace/mix"); w::file(ui, &mut self.audio, AUDIO, "audio"); ui.end_row();
            w::label(ui, "Volume / norm", "orig / new"); ui.horizontal(|ui| { ui.add(egui::Slider::new(&mut self.volume, 0.0..=3.0)); ui.add(egui::Slider::new(&mut self.audio_volume, 0.0..=3.0)); ui.checkbox(&mut self.normalize, "normalize"); }); ui.end_row();
            w::label(ui, "Export", "crf/preset"); ui.horizontal(|ui| { ui.add(egui::DragValue::new(&mut self.crf).range(10..=40)); w::choice(ui, "ed-preset", &mut self.preset, &[("ultrafast","ultrafast"),("fast","fast"),("medium","medium"),("slow","slow")]); }); ui.end_row();
            w::label(ui, "Output folder", ""); w::folder(ui, &mut self.out, "default: editor/out"); ui.end_row();
        });
    }
    fn args(&self) -> Result<Vec<String>, String> {
        if self.input.trim().is_empty() { return Err("choose input video".into()); }
        let mut a = vec!["--input".into(), self.input.trim().into()];
        opt(&mut a,"--mode",&self.mode);
        opt(&mut a,"--start",&self.start); opt(&mut a,"--end",&self.end); opt(&mut a,"--duration",&self.duration);
        if (self.speed-1.0).abs()>0.001 { a.extend(["--speed".into(), format!("{:.3}",self.speed)]); }
        flag(&mut a,"--reverse",self.reverse);
        if self.width>0 { num(&mut a,"--width",self.width,0); }
        if self.height>0 { num(&mut a,"--height",self.height,0); }
        opt(&mut a,"--fit",&self.fit); opt(&mut a,"--rotate",&self.rotate); flag(&mut a,"--flip-h",self.flip_h); flag(&mut a,"--flip-v",self.flip_v);
        if self.brightness.abs()>0.001 { a.extend(["--brightness".into(), format!("{:.3}",self.brightness)]); }
        if (self.contrast-1.0).abs()>0.001 { a.extend(["--contrast".into(), format!("{:.3}",self.contrast)]); }
        if (self.saturation-1.0).abs()>0.001 { a.extend(["--saturation".into(), format!("{:.3}",self.saturation)]); }
        if (self.gamma-1.0).abs()>0.001 { a.extend(["--gamma".into(), format!("{:.3}",self.gamma)]); }
        flag(&mut a,"--grayscale",self.grayscale); flag(&mut a,"--vignette",self.vignette);
        if self.fade_in>0.0 { a.extend(["--fade-in".into(), format!("{:.3}",self.fade_in)]); }
        if self.fade_out>0.0 { a.extend(["--fade-out".into(), format!("{:.3}",self.fade_out)]); }
        opt(&mut a,"--text",&self.text); if self.font_size!=48 { num(&mut a,"--font-size",self.font_size,48); }
        opt(&mut a,"--font-color",&self.font_color); opt(&mut a,"--image",&self.image);
        opt(&mut a,"--audio",&self.audio); opt(&mut a,"--audio-mode",&self.audio_mode);
        if (self.volume-1.0).abs()>0.001 { a.extend(["--volume".into(), format!("{:.3}",self.volume)]); }
        if (self.audio_volume-1.0).abs()>0.001 { a.extend(["--audio-volume".into(), format!("{:.3}",self.audio_volume)]); }
        flag(&mut a,"--normalize",self.normalize);
        if self.crf!=18 { num(&mut a,"--crf",self.crf,18); }
        opt(&mut a,"--preset",&self.preset); opt(&mut a,"--out",&self.out);
        Ok(a)
    }
    fn needs(&self, _llm: &Llm) -> Needs { Needs::default() }
    fn out_dir(&self, root: &Path) -> PathBuf { out_or(&self.out, root.join("editor").join("out")) }
    fn drop_files(&mut self, files: Vec<PathBuf>) { if let Some(f)=files.into_iter().next() { self.input=f.display().to_string(); } }
}

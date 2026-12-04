use std::path::{Path, PathBuf};
use eframe::egui;
use serde::{Deserialize, Serialize};
use super::widgets as w;
use super::{Flow, Llm, Needs, flag, opt, out_or};
const VIDEO: (&str, &[&str]) = ("Video/Audio", &["mp4","mov","mkv","webm","avi","mp3","wav","m4a"]);
const AUDIO: (&str, &[&str]) = ("Audio", &["mp3","wav","m4a","flac","aac","ogg"]);

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct AudioEdit {
    input: String, audio: String, mode: String, volume: f32, audio_volume: f32, fade_in: f32, fade_out: f32, normalize: bool, out: String,
}
impl Default for AudioEdit {
    fn default() -> Self { Self { input:String::new(), audio:String::new(), mode:"replace".into(), volume:1.0, audio_volume:1.0, fade_in:0.0, fade_out:0.0, normalize:false, out:String::new() } }
}
impl Flow for AudioEdit {
    fn title(&self) -> &'static str { "Edit: Audio" }
    fn blurb(&self) -> &'static str { "Replace, mix, mute, or extract audio; adjust volume, fades, and normalization." }
    fn script(&self) -> &'static str { "workflows/audioedit/audio_edit.py" }
    fn ui(&mut self, ui: &mut egui::Ui, _root: &Path) {
        w::form(ui, "audioedit", |ui| {
            w::label(ui, "Input video", ""); w::file(ui, &mut self.input, VIDEO, "video"); ui.end_row();
            w::label(ui, "Mode", ""); w::choice(ui, "ae-mode", &mut self.mode, &[("replace","Replace audio"),("mix","Mix audio"),("mute","Mute"),("extract","Extract audio")]); ui.end_row();
            w::label(ui, "Audio file", "for replace/mix"); w::file(ui, &mut self.audio, AUDIO, "audio file"); ui.end_row();
            w::label(ui, "Original volume", ""); ui.add(egui::Slider::new(&mut self.volume, 0.0..=3.0)); ui.end_row();
            w::label(ui, "New audio volume", ""); ui.add(egui::Slider::new(&mut self.audio_volume, 0.0..=3.0)); ui.end_row();
            w::label(ui, "Fade in/out (s)", ""); ui.horizontal(|ui| { ui.add(egui::DragValue::new(&mut self.fade_in).range(0.0..=30.0).speed(0.1)); ui.add(egui::DragValue::new(&mut self.fade_out).range(0.0..=30.0).speed(0.1)); }); ui.end_row();
            w::label(ui, "Normalize", ""); ui.checkbox(&mut self.normalize, "loudness normalize"); ui.end_row();
            w::label(ui, "Output folder", ""); w::folder(ui, &mut self.out, "default: audioedit/out"); ui.end_row();
        });
    }
    fn args(&self) -> Result<Vec<String>, String> {
        if self.input.trim().is_empty() { return Err("choose input video".into()); }
        let mut a = vec!["--input".into(), self.input.trim().into(), "--mode".into(), self.mode.clone()];
        opt(&mut a,"--audio",&self.audio);
        if (self.volume-1.0).abs()>0.001 { a.extend(["--volume".into(), format!("{:.3}",self.volume)]); }
        if (self.audio_volume-1.0).abs()>0.001 { a.extend(["--audio-volume".into(), format!("{:.3}",self.audio_volume)]); }
        if self.fade_in>0.0 { a.extend(["--fade-in".into(), format!("{:.3}",self.fade_in)]); }
        if self.fade_out>0.0 { a.extend(["--fade-out".into(), format!("{:.3}",self.fade_out)]); }
        flag(&mut a,"--normalize",self.normalize); opt(&mut a,"--out",&self.out); Ok(a)
    }
    fn needs(&self, _llm: &Llm) -> Needs { Needs::default() }
    fn out_dir(&self, root: &Path) -> PathBuf { out_or(&self.out, root.join("audioedit").join("out")) }
    fn drop_files(&mut self, files: Vec<PathBuf>) { if let Some(f)=files.into_iter().next() { self.input=f.display().to_string(); } }
}

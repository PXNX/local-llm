use std::path::{Path, PathBuf};

use eframe::egui;
use serde::{Deserialize, Serialize};

use super::widgets as w;
use super::{Flow, Llm, Needs, opt, out_or};

const MEDIA: (&str, &[&str]) = ("Media", &["mp4","mov","mkv","webm","avi","mp3","wav","m4a","flac"]);

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Chapters {
    input: String,
    scene_threshold: f32,
    silence_noise: String,
    silence_min: f32,
    min_chapter: f32,
    out: String,
}

impl Default for Chapters {
    fn default() -> Self { Self { input: String::new(), scene_threshold: 0.30, silence_noise: "-30dB".into(), silence_min: 0.8, min_chapter: 20.0, out: String::new() } }
}

impl Flow for Chapters {
    fn title(&self) -> &'static str { "Auto-Chapters / Highlights" }
    fn blurb(&self) -> &'static str { "Detect scene changes and silences to generate chapter markers, JSON, and YouTube chapter text." }
    fn script(&self) -> &'static str { "workflows/chapters/make_chapters.py" }
    fn rust_tool(&self) -> Option<&'static str> { Some("chapters") }

    fn ui(&mut self, ui: &mut egui::Ui, _root: &Path) {
        w::form(ui, "chapters", |ui| {
            w::label(ui, "Input media", ""); w::file(ui, &mut self.input, MEDIA, "media"); ui.end_row();
            w::label(ui, "Scene threshold", "0-1, lower = more sensitive"); ui.add(egui::Slider::new(&mut self.scene_threshold, 0.05..=0.8)); ui.end_row();
            w::label(ui, "Silence noise", "ffmpeg silencedetect noise"); ui.text_edit_singleline(&mut self.silence_noise); ui.end_row();
            w::label(ui, "Silence min", "seconds"); ui.add(egui::DragValue::new(&mut self.silence_min).range(0.1..=10.0).speed(0.1)); ui.end_row();
            w::label(ui, "Min chapter", "seconds between chapters"); ui.add(egui::DragValue::new(&mut self.min_chapter).range(5.0..=600.0).speed(1.0)); ui.end_row();
            w::label(ui, "Output folder", ""); w::folder(ui, &mut self.out, "default: chapters/out"); ui.end_row();
        });
    }

    fn args(&self) -> Result<Vec<String>, String> {
        if self.input.trim().is_empty() { return Err("choose input media".into()); }
        if !Path::new(self.input.trim()).exists() { return Err(format!("not found: {}", self.input)); }
        let mut a = vec!["--input".into(), self.input.trim().into()];
        if (self.scene_threshold - 0.30).abs() > 0.001 { a.extend(["--scene-threshold".into(), format!("{:.2}", self.scene_threshold)]); }
        opt(&mut a, "--silence-noise", &self.silence_noise);
        if (self.silence_min - 0.8).abs() > 0.001 { a.extend(["--silence-min".into(), format!("{:.2}", self.silence_min)]); }
        if (self.min_chapter - 20.0).abs() > 0.001 { a.extend(["--min-chapter".into(), format!("{:.1}", self.min_chapter)]); }
        opt(&mut a, "--out", &self.out);
        Ok(a)
    }

    fn needs(&self, _llm: &Llm) -> Needs { Needs::default() }
    fn out_dir(&self, root: &Path) -> PathBuf { out_or(&self.out, root.join("chapters").join("out")) }
    fn drop_files(&mut self, files: Vec<PathBuf>) { if let Some(f)=files.into_iter().next() { self.input=f.display().to_string(); } }
}

use std::path::{Path, PathBuf};

use eframe::egui;
use serde::{Deserialize, Serialize};

use super::widgets as w;
use super::{Flow, Llm, Needs, filled, opt, out_or};

const IMAGES: (&str, &[&str]) = ("Images", &["png","jpg","jpeg","webp"]);

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Thumbnail {
    title: String,
    subtitle: String,
    background: String,
    brand_kit: String,
    presets: Vec<String>,
    width: u32,
    height: u32,
    out: String,
}

impl Default for Thumbnail {
    fn default() -> Self {
        Self { title: String::new(), subtitle: String::new(), background: String::new(), brand_kit: String::new(), presets: vec!["youtube".into()], width: 0, height: 0, out: String::new() }
    }
}

impl Flow for Thumbnail {
    fn title(&self) -> &'static str { "Thumbnail / Poster" }
    fn blurb(&self) -> &'static str { "Generate branded thumbnail/poster variants (YouTube, Shorts, square, Twitter) from title + background + brand kit." }
    fn script(&self) -> &'static str { "workflows/thumbnail/make_thumbnail.py" }

    fn ui(&mut self, ui: &mut egui::Ui, _root: &Path) {
        w::form(ui, "thumb", |ui| {
            w::label(ui, "Title", ""); ui.text_edit_singleline(&mut self.title); ui.end_row();
            w::label(ui, "Subtitle", ""); ui.text_edit_singleline(&mut self.subtitle); ui.end_row();
            w::label(ui, "Background", "optional image"); w::file(ui, &mut self.background, IMAGES, "background"); ui.end_row();
            w::label(ui, "Brand kit", "optional brand_kit.json"); w::file(ui, &mut self.brand_kit, ("JSON", &["json"]), "brand_kit.json"); ui.end_row();
            w::label(ui, "Presets", "youtube/shorts/square/twitter"); w::list(ui, "thumb-presets", &mut self.presets, "preset", None, false); ui.end_row();
            w::label(ui, "Custom size", "0 = ignore"); ui.horizontal(|ui| { ui.add(egui::DragValue::new(&mut self.width).range(0..=4096)); ui.label("x"); ui.add(egui::DragValue::new(&mut self.height).range(0..=4096)); }); ui.end_row();
            w::label(ui, "Output folder", ""); w::folder(ui, &mut self.out, "default: thumbnail/out"); ui.end_row();
        });
    }

    fn args(&self) -> Result<Vec<String>, String> {
        if self.title.trim().is_empty() { return Err("enter a title".into()); }
        let mut a = vec!["--title".into(), self.title.trim().into()];
        opt(&mut a, "--subtitle", &self.subtitle);
        opt(&mut a, "--background", &self.background);
        opt(&mut a, "--brand-kit", &self.brand_kit);
        for p in filled(&self.presets) { a.extend(["--preset".into(), p]); }
        if self.width>0 && self.height>0 { a.extend(["--width".into(), self.width.to_string(), "--height".into(), self.height.to_string()]); }
        opt(&mut a, "--out", &self.out);
        Ok(a)
    }

    fn needs(&self, _llm: &Llm) -> Needs { Needs::default() }
    fn out_dir(&self, root: &Path) -> PathBuf { out_or(&self.out, root.join("thumbnail").join("out")) }
    fn drop_files(&mut self, files: Vec<PathBuf>) {
        if let Some(f) = files.into_iter().next() { self.background = f.display().to_string(); }
    }
}

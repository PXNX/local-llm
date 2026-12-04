use std::path::{Path, PathBuf};

use eframe::egui;
use serde::{Deserialize, Serialize};

use super::widgets as w;
use super::{Flow, Llm, Needs, num, opt, out_or};

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Gallery {
    scan_dir: String,
    title: String,
    limit: u32,
    out: String,
}

impl Default for Gallery {
    fn default() -> Self { Self { scan_dir: String::new(), title: "Asset Gallery".into(), limit: 500, out: String::new() } }
}

impl Flow for Gallery {
    fn title(&self) -> &'static str { "Gallery Export" }
    fn blurb(&self) -> &'static str { "Scan a folder and generate a browsable HTML gallery with thumbnails/previews." }
    fn script(&self) -> &'static str { "workflows/gallery/make_gallery.py" }
    fn rust_tool(&self) -> Option<&'static str> { Some("gallery") }

    fn ui(&mut self, ui: &mut egui::Ui, _root: &Path) {
        w::form(ui, "gallery", |ui| {
            w::label(ui, "Scan dir", "folder with media/assets"); w::folder(ui, &mut self.scan_dir, "folder to scan"); ui.end_row();
            w::label(ui, "Title", ""); ui.text_edit_singleline(&mut self.title); ui.end_row();
            w::label(ui, "Limit", "max items"); ui.add(egui::DragValue::new(&mut self.limit).range(1..=10000)); ui.end_row();
            w::label(ui, "Output folder", ""); w::folder(ui, &mut self.out, "default: gallery/out"); ui.end_row();
        });
    }

    fn args(&self) -> Result<Vec<String>, String> {
        if self.scan_dir.trim().is_empty() { return Err("choose a scan folder".into()); }
        if !Path::new(self.scan_dir.trim()).exists() { return Err(format!("not found: {}", self.scan_dir)); }
        let mut a = vec!["--scan-dir".into(), self.scan_dir.trim().into()];
        opt(&mut a, "--title", &self.title);
        if self.limit != 500 { num(&mut a, "--limit", self.limit, 500); }
        opt(&mut a, "--out", &self.out);
        Ok(a)
    }

    fn needs(&self, _llm: &Llm) -> Needs { Needs::default() }
    fn out_dir(&self, root: &Path) -> PathBuf { out_or(&self.out, root.join("gallery").join("out")) }
    fn drop_files(&mut self, files: Vec<PathBuf>) { if let Some(f)=files.into_iter().next() { self.scan_dir=f.display().to_string(); } }
}

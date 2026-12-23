use std::path::{Path, PathBuf};

use eframe::egui;
use serde::{Deserialize, Serialize};

use super::widgets as w;
use super::{Flow, Llm, Needs, each, filled, flag, num, opt, out_or};

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct AssetLibrary {
    scan_dirs: Vec<String>,
    ext: Vec<String>,
    limit: u32,
    hash: bool,
    hash_limit_mb: u32,
    out: String,
}

impl Default for AssetLibrary {
    fn default() -> Self {
        Self { scan_dirs: Vec::new(), ext: Vec::new(), limit: 0, hash: true, hash_limit_mb: 512, out: String::new() }
    }
}

impl Flow for AssetLibrary {
    fn title(&self) -> &'static str { "Asset Library / Tagger" }
    fn blurb(&self) -> &'static str { "Scan output folders, collect metadata/tags, detect duplicates, and write JSON/CSV/Markdown manifests." }
    fn script(&self) -> &'static str { "workflows/assets/scan_assets.py" }
    fn rust_tool(&self) -> Option<&'static str> { Some("asset-scan") }

    fn ui(&mut self, ui: &mut egui::Ui, _root: &Path) {
        w::form(ui, "assetlib", |ui| {
            w::label(ui, "Scan dirs", "folders to scan; empty = repo root"); w::list(ui, "asset-scan", &mut self.scan_dirs, "folder", None, true); ui.end_row();
            w::label(ui, "Extensions", "optional filters like .mp4 .png"); w::list(ui, "asset-ext", &mut self.ext, "ext", None, false); ui.end_row();
            w::label(ui, "Limit", "0 = all files"); ui.add(egui::DragValue::new(&mut self.limit).range(0..=500000)); ui.end_row();
            w::label(ui, "Hash dupes", "sha256 for exact duplicates"); ui.checkbox(&mut self.hash, "compute sha256"); ui.end_row();
            w::label(ui, "Hash limit MB", "skip hashing larger files"); ui.add(egui::DragValue::new(&mut self.hash_limit_mb).range(1..=8192)); ui.end_row();
            w::label(ui, "Output folder", ""); w::folder(ui, &mut self.out, "default: assets/out"); ui.end_row();
        });
    }

    fn args(&self) -> Result<Vec<String>, String> {
        let mut a = Vec::new();
        each(&mut a, "--scan-dir", &filled(&self.scan_dirs));
        each(&mut a, "--ext", &filled(&self.ext));
        if self.limit > 0 { num(&mut a, "--limit", self.limit, 0); }
        flag(&mut a, "--hash", self.hash);
        if self.hash { num(&mut a, "--hash-limit-mb", self.hash_limit_mb, 512); }
        opt(&mut a, "--out", &self.out);
        Ok(a)
    }

    fn needs(&self, _llm: &Llm) -> Needs { Needs::default() }
    fn out_dir(&self, root: &Path) -> PathBuf { out_or(&self.out, root.join("assets").join("out")) }
    fn drop_files(&mut self, files: Vec<PathBuf>) {
        for f in files { self.scan_dirs.push(f.display().to_string()); }
    }
}

use std::path::{Path, PathBuf};

use eframe::egui;
use serde::{Deserialize, Serialize};

use super::widgets as w;
use super::{Flow, Llm, Needs, flag, opt, out_or};

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Pipeline {
    pipeline: String,
    continue_on_error: bool,
    out: String,
}

impl Flow for Pipeline {
    fn title(&self) -> &'static str { "Batch Pipeline Presets" }
    fn blurb(&self) -> &'static str { "Run a JSON-defined sequence of local-llm scripts step by step, with logs and a report." }
    fn script(&self) -> &'static str { "workflows/pipeline/run_pipeline.py" }

    fn ui(&mut self, ui: &mut egui::Ui, _root: &Path) {
        w::form(ui, "pipeline", |ui| {
            w::label(ui, "Pipeline JSON", "steps: [{title, script, args}]"); w::file(ui, &mut self.pipeline, ("JSON", &["json"]), "pipeline.json"); ui.end_row();
            w::label(ui, "Continue on error", "run remaining steps after failure"); ui.checkbox(&mut self.continue_on_error, "continue on error"); ui.end_row();
            w::label(ui, "Output folder", ""); w::folder(ui, &mut self.out, "default: pipeline/out"); ui.end_row();
        });
    }

    fn args(&self) -> Result<Vec<String>, String> {
        if self.pipeline.trim().is_empty() { return Err("choose a pipeline JSON file".into()); }
        if !Path::new(self.pipeline.trim()).exists() { return Err(format!("not found: {}", self.pipeline)); }
        let mut a = vec!["--pipeline".into(), self.pipeline.trim().into()];
        flag(&mut a, "--continue-on-error", self.continue_on_error);
        opt(&mut a, "--out", &self.out);
        Ok(a)
    }

    fn needs(&self, _llm: &Llm) -> Needs { Needs::default() }
    fn out_dir(&self, root: &Path) -> PathBuf { out_or(&self.out, root.join("pipeline").join("out")) }
    fn drop_files(&mut self, files: Vec<PathBuf>) { if let Some(f)=files.into_iter().next() { self.pipeline=f.display().to_string(); } }
}

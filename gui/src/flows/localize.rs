use std::path::{Path, PathBuf};

use eframe::egui;
use serde::{Deserialize, Serialize};

use super::widgets as w;
use super::{Flow, Llm, Needs, each, filled, num, opt, out_or};

const CAPS: (&str, &[&str]) = ("Subtitles", &["srt","vtt","txt"]);

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Localize {
    input: String,
    langs: Vec<String>,
    source_lang: String,
    batch_size: u32,
    out: String,
}

impl Default for Localize {
    fn default() -> Self {
        Self { input: String::new(), langs: vec!["German".into()], source_lang: "auto".into(), batch_size: 20, out: String::new() }
    }
}

impl Flow for Localize {
    fn title(&self) -> &'static str { "Localization Pack" }
    fn blurb(&self) -> &'static str { "Translate SRT subtitles into target languages via LLM and produce localized SRT + manifest." }
    fn script(&self) -> &'static str { "workflows/localize/localize_pack.py" }

    fn ui(&mut self, ui: &mut egui::Ui, _root: &Path) {
        w::form(ui, "localize", |ui| {
            w::label(ui, "Input SRT", "subtitle file to translate"); w::file(ui, &mut self.input, CAPS, "srt"); ui.end_row();
            w::label(ui, "Target languages", "e.g. German, Spanish"); w::list(ui, "loc-langs", &mut self.langs, "language", None, false); ui.end_row();
            w::label(ui, "Source lang", "auto or language name/code"); ui.text_edit_singleline(&mut self.source_lang); ui.end_row();
            w::label(ui, "Batch size", "subtitle blocks per LLM request"); ui.add(egui::DragValue::new(&mut self.batch_size).range(1..=100)); ui.end_row();
            w::label(ui, "Output folder", ""); w::folder(ui, &mut self.out, "default: localize/out"); ui.end_row();
        });
    }

    fn args(&self) -> Result<Vec<String>, String> {
        if self.input.trim().is_empty() { return Err("choose an input SRT file".into()); }
        if !Path::new(self.input.trim()).exists() { return Err(format!("not found: {}", self.input)); }
        let langs = filled(&self.langs);
        if langs.is_empty() { return Err("add at least one target language".into()); }
        let mut a = vec!["--input".into(), self.input.trim().into()];
        each(&mut a, "--lang", &langs);
        opt(&mut a, "--source-lang", &self.source_lang);
        if self.batch_size != 20 { num(&mut a, "--batch-size", self.batch_size, 20); }
        opt(&mut a, "--out", &self.out);
        Ok(a)
    }

    fn needs(&self, llm: &Llm) -> Needs { let mut n = Needs::default(); n.llm(llm); n }
    fn out_dir(&self, root: &Path) -> PathBuf { out_or(&self.out, root.join("localize").join("out")) }
    fn drop_files(&mut self, files: Vec<PathBuf>) { if let Some(f)=files.into_iter().next() { self.input=f.display().to_string(); } }
}

use std::path::{Path, PathBuf};

use eframe::egui;
use serde::{Deserialize, Serialize};

use super::widgets as w;
use super::{Flow, Llm, Needs, flag, num, opt, out_or};

const MEDIA: (&str, &[&str]) = ("Media", &["mp4", "mov", "mkv", "webm", "png", "jpg", "jpeg", "webp", "mp3", "wav"]);

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct VideoProd {
    template: String,
    title: String,
    script_text: String,
    hook: String,
    cta: String,
    brand_kit: String,
    media: Vec<String>,
    logo: String,
    music: String,
    voiceover: String,
    aspect: String,
    duration: u32,
    subtitles: bool,
    watermark: bool,
    out: String,
}

impl Default for VideoProd {
    fn default() -> Self {
        Self {
            template: "promo".into(),
            title: String::new(),
            script_text: String::new(),
            hook: String::new(),
            cta: String::new(),
            brand_kit: String::new(),
            media: vec![String::new()],
            logo: String::new(),
            music: String::new(),
            voiceover: String::new(),
            aspect: "16:9".into(),
            duration: 30,
            subtitles: true,
            watermark: false,
            out: String::new(),
        }
    }
}

impl Flow for VideoProd {
    fn title(&self) -> &'static str { "Video Producer" }
    fn blurb(&self) -> &'static str { "Template-driven branded videos: promo, explainer, talking head, repurposer, testimonial, internal update, localization. Embeds Brand Kit/CI." }
    fn script(&self) -> &'static str { "workflows/video/produce.py" }

    fn ui(&mut self, ui: &mut egui::Ui, _root: &Path) {
        w::form(ui, "videoprod", |ui| {
            w::label(ui, "Template", "");
            egui::ComboBox::from_id_salt("vp-template").selected_text(&self.template).show_ui(ui, |ui| {
                for t in ["promo", "explainer", "talking-head", "repurposer", "testimonial", "internal-update", "localization"] {
                    ui.selectable_value(&mut self.template, t.to_string(), t);
                }
            });
            ui.end_row();
            w::label(ui, "Title", ""); ui.text_edit_singleline(&mut self.title); ui.end_row();
            w::label(ui, "Hook", "first 3 seconds"); ui.text_edit_singleline(&mut self.hook); ui.end_row();
            w::label(ui, "Script / message", ""); ui.add(egui::TextEdit::multiline(&mut self.script_text).desired_rows(4).desired_width(420.0)); ui.end_row();
            w::label(ui, "CTA", ""); ui.text_edit_singleline(&mut self.cta); ui.end_row();
            w::label(ui, "Brand Kit JSON", "from Brand Kit flow"); w::file(ui, &mut self.brand_kit, ("JSON", &["json"]), "brand_kit.json"); ui.end_row();
            w::label(ui, "Media inputs", "images/videos/audio"); w::list(ui, "vp-media", &mut self.media, "media file", Some(MEDIA), false); ui.end_row();
            w::label(ui, "Logo", "optional override"); w::file(ui, &mut self.logo, ("Images", &["png","jpg","jpeg","webp"]), "logo"); ui.end_row();
            w::label(ui, "Music", "optional"); w::file(ui, &mut self.music, ("Audio", &["mp3","wav","m4a","flac"]), "music"); ui.end_row();
            w::label(ui, "Voiceover", "optional"); w::file(ui, &mut self.voiceover, ("Audio", &["mp3","wav","m4a","flac"]), "voiceover"); ui.end_row();
            w::label(ui, "Aspect", ""); egui::ComboBox::from_id_salt("vp-aspect").selected_text(&self.aspect).show_ui(ui, |ui| { for a in ["16:9","9:16","1:1"] { ui.selectable_value(&mut self.aspect, a.to_string(), a); } }); ui.end_row();
            w::label(ui, "Target seconds", ""); ui.add(egui::DragValue::new(&mut self.duration).range(5..=600)); ui.end_row();
            w::label(ui, "Options", ""); ui.vertical(|ui| { ui.checkbox(&mut self.subtitles, "Subtitles"); ui.checkbox(&mut self.watermark, "Watermark/logo overlay"); }); ui.end_row();
            w::label(ui, "Output folder", ""); w::folder(ui, &mut self.out, "default: video/out/producer"); ui.end_row();
        });
    }

    fn args(&self) -> Result<Vec<String>, String> {
        let mut a = Vec::new();
        opt(&mut a, "--template", &self.template);
        opt(&mut a, "--title", &self.title);
        opt(&mut a, "--script-text", &self.script_text);
        opt(&mut a, "--hook", &self.hook);
        opt(&mut a, "--cta", &self.cta);
        opt(&mut a, "--brand-kit", &self.brand_kit);
        for m in &self.media { let m=m.trim(); if !m.is_empty() { a.extend(["--media".into(), m.to_string()]); } }
        opt(&mut a, "--logo", &self.logo);
        opt(&mut a, "--music", &self.music);
        opt(&mut a, "--voiceover", &self.voiceover);
        opt(&mut a, "--aspect", &self.aspect);
        num(&mut a, "--duration", self.duration, 30);
        flag(&mut a, "--subtitles", self.subtitles);
        flag(&mut a, "--watermark", self.watermark);
        opt(&mut a, "--out", &self.out);
        Ok(a)
    }

    fn needs(&self, _llm: &Llm) -> Needs { Needs::default() }
    fn out_dir(&self, root: &Path) -> PathBuf { out_or(&self.out, root.join("video").join("out").join("producer")) }
    fn prompts_for_history(&self) -> Vec<String> {
        let mut v = Vec::new();
        if !self.title.trim().is_empty() { v.push(self.title.trim().to_string()); }
        if !self.script_text.trim().is_empty() { v.push(self.script_text.trim().to_string()); }
        v
    }
}

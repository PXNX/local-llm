use std::path::{Path, PathBuf};

use eframe::egui;
use serde::{Deserialize, Serialize};

use super::widgets as w;
use super::{Flow, Llm, Needs, flag, opt, out_or};

const IMAGES: (&str, &[&str]) = ("Images", &["png", "jpg", "jpeg", "webp", "svg"]);

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct BrandKit {
    name: String,
    handle: String,
    website: String,
    tagline: String,
    primary_color: String,
    secondary_color: String,
    accent_color: String,
    background_color: String,
    text_color: String,
    font_title: String,
    font_body: String,
    logo: String,
    watermark: String,
    outro_text: String,
    cta: String,
    subtitles: bool,
    lower_thirds: bool,
    watermark_enabled: bool,
    out: String,
}

impl Default for BrandKit {
    fn default() -> Self {
        Self {
            name: String::new(),
            handle: String::new(),
            website: String::new(),
            tagline: String::new(),
            primary_color: "#6C5CE7".into(),
            secondary_color: "#111827".into(),
            accent_color: "#22D3EE".into(),
            background_color: "#0B1020".into(),
            text_color: "#F8FAFC".into(),
            font_title: "Fredoka".into(),
            font_body: "Inter".into(),
            logo: String::new(),
            watermark: String::new(),
            outro_text: "Thanks for watching".into(),
            cta: "Follow for more".into(),
            subtitles: true,
            lower_thirds: true,
            watermark_enabled: false,
            out: String::new(),
        }
    }
}

impl Flow for BrandKit {
    fn title(&self) -> &'static str { "Brand Kit / CI" }
    fn blurb(&self) -> &'static str { "Define your brand identity once: colors, fonts, logo, handle, outro and CTA. Other video flows can reuse it for consistent CI." }
    fn script(&self) -> &'static str { "workflows/video/brand_kit.py" }

    fn ui(&mut self, ui: &mut egui::Ui, _root: &Path) {
        w::form(ui, "brandkit", |ui| {
            w::label(ui, "Brand name", ""); ui.text_edit_singleline(&mut self.name); ui.end_row();
            w::label(ui, "Handle", "e.g. @channel"); ui.text_edit_singleline(&mut self.handle); ui.end_row();
            w::label(ui, "Website", ""); ui.text_edit_singleline(&mut self.website); ui.end_row();
            w::label(ui, "Tagline", ""); ui.text_edit_singleline(&mut self.tagline); ui.end_row();
            w::label(ui, "Primary color", "#RRGGBB"); ui.text_edit_singleline(&mut self.primary_color); ui.end_row();
            w::label(ui, "Secondary color", "#RRGGBB"); ui.text_edit_singleline(&mut self.secondary_color); ui.end_row();
            w::label(ui, "Accent color", "#RRGGBB"); ui.text_edit_singleline(&mut self.accent_color); ui.end_row();
            w::label(ui, "Background", "#RRGGBB"); ui.text_edit_singleline(&mut self.background_color); ui.end_row();
            w::label(ui, "Text color", "#RRGGBB"); ui.text_edit_singleline(&mut self.text_color); ui.end_row();
            w::label(ui, "Title font", ""); ui.text_edit_singleline(&mut self.font_title); ui.end_row();
            w::label(ui, "Body font", ""); ui.text_edit_singleline(&mut self.font_body); ui.end_row();
            w::label(ui, "Logo", "optional"); w::file(ui, &mut self.logo, IMAGES, "logo image"); ui.end_row();
            w::label(ui, "Watermark", "optional"); w::file(ui, &mut self.watermark, IMAGES, "watermark image"); ui.end_row();
            w::label(ui, "Outro text", ""); ui.text_edit_singleline(&mut self.outro_text); ui.end_row();
            w::label(ui, "CTA", "call to action"); ui.text_edit_singleline(&mut self.cta); ui.end_row();
            w::label(ui, "Defaults", "");
            ui.vertical(|ui| {
                ui.checkbox(&mut self.subtitles, "Subtitles by default");
                ui.checkbox(&mut self.lower_thirds, "Lower thirds by default");
                ui.checkbox(&mut self.watermark_enabled, "Watermark enabled");
            });
            ui.end_row();
            w::label(ui, "Output folder", ""); w::folder(ui, &mut self.out, "default: video/out/brandkit"); ui.end_row();
        });
    }

    fn args(&self) -> Result<Vec<String>, String> {
        let mut a = Vec::new();
        opt(&mut a, "--name", &self.name);
        opt(&mut a, "--handle", &self.handle);
        opt(&mut a, "--website", &self.website);
        opt(&mut a, "--tagline", &self.tagline);
        opt(&mut a, "--primary-color", &self.primary_color);
        opt(&mut a, "--secondary-color", &self.secondary_color);
        opt(&mut a, "--accent-color", &self.accent_color);
        opt(&mut a, "--background-color", &self.background_color);
        opt(&mut a, "--text-color", &self.text_color);
        opt(&mut a, "--font-title", &self.font_title);
        opt(&mut a, "--font-body", &self.font_body);
        opt(&mut a, "--logo", &self.logo);
        opt(&mut a, "--watermark", &self.watermark);
        opt(&mut a, "--outro-text", &self.outro_text);
        opt(&mut a, "--cta", &self.cta);
        flag(&mut a, "--subtitles", self.subtitles);
        flag(&mut a, "--lower-thirds", self.lower_thirds);
        flag(&mut a, "--watermark-enabled", self.watermark_enabled);
        opt(&mut a, "--out", &self.out);
        Ok(a)
    }

    fn needs(&self, _llm: &Llm) -> Needs { Needs::default() }
    fn out_dir(&self, root: &Path) -> PathBuf { out_or(&self.out, root.join("video").join("out").join("brandkit")) }
}

use std::path::{Path, PathBuf};

use eframe::egui;
use serde::{Deserialize, Serialize};

use super::widgets as w;
use super::{Flow, IMAGES, Llm, Needs, WAN5B, each, filled, flag, num, opt, out_or, required_file};

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Img2Video {
    /// Text-to-video: no start image, the clip is made from `text` alone.
    from_text: bool,
    text: String,
    /// Use the text as the prompt as it is instead of letting the LLM write detailed prompts.
    exact: bool,
    aspect: String,
    image: String,
    prompts: Vec<String>,
    count: u32,
    seconds: f32,
    res: String,
    size: u32,
    steps: u32,
    cfg: f32,
    seed: Option<i64>,
    backend: String,
    #[serde(default)]
    brand_kit: String,
    out: String,
}

impl Default for Img2Video {
    fn default() -> Self {
        Self {
            from_text: false,
            text: String::new(),
            exact: false,
            aspect: "16:9".into(),
            image: String::new(),
            prompts: Vec::new(),
            count: 1,
            seconds: 3.0,
            res: "480p".into(),
            size: 832,
            steps: 20,
            cfg: 5.0,
            seed: None,
            backend: "wan".into(),
            brand_kit: String::new(),
            out: String::new(),
        }
    }
}

impl Flow for Img2Video {
    fn title(&self) -> &'static str {
        "Image / text to video"
    }
    fn blurb(&self) -> &'static str {
        "Still image or a description -> short MP4 clip with Wan 2.2 5B; the LLM writes the detailed prompt if you don't."
    }
    fn script(&self) -> &'static str {
        "img2video/make_video.py"
    }

    fn ui(&mut self, ui: &mut egui::Ui, _root: &Path) {
        w::form(ui, "img2video", |ui| {
            w::label(ui, "Backend", "Wan uses ComfyUI diffusion; Blender generates a 3D/scripted render via Blender CLI");
            w::choice(
                ui,
                "backend",
                &mut self.backend,
                &[("wan", "Wan 2.2 (ComfyUI)"), ("blender", "Blender (3D render script)")],
            );
            ui.end_row();
            w::label(ui, "Start from", "the same model animates a picture or makes a clip from a description alone");
            ui.horizontal(|ui| {
                ui.radio_value(&mut self.from_text, false, "an image");
                ui.radio_value(&mut self.from_text, true, "a description (text to video)");
            });
            ui.end_row();
            if self.from_text {
                w::label(ui, "Description", "what the clip shows: subject, what it does, where");
                ui.add(egui::TextEdit::multiline(&mut self.text).desired_rows(2).hint_text("e.g. a red fox runs through deep snow at sunrise"));
                ui.end_row();
                w::label(ui, "Prompt", "Wan follows long, detailed prompts much better than a short idea");
                ui.checkbox(&mut self.exact, "use my text as it is (default: the LLM writes detailed prompts from it)");
                ui.end_row();
                w::label(ui, "Shape", "");
                w::choice(
                    ui,
                    "aspect",
                    &mut self.aspect,
                    &[("16:9", "16:9 landscape"), ("9:16", "9:16 vertical (Shorts/Reels)"), ("1:1", "1:1 square"), ("4:3", "4:3"), ("3:4", "3:4")],
                );
                ui.end_row();
            } else {
                w::label(ui, "Start image", "");
                w::file(ui, &mut self.image, IMAGES, "jpg/png/webp");
                ui.end_row();
                w::label(ui, "Motion prompts", "empty = the vision LLM writes them");
                w::list(ui, "prompts", &mut self.prompts, "what moves + one camera move", None, false);
                ui.end_row();
            }
            w::label(ui, "Clips", "each with its own prompt and seed");
            ui.add(egui::DragValue::new(&mut self.count).range(1..=10));
            ui.end_row();
            w::label(ui, "Length", "max ~5 s on 6 GB VRAM");
            ui.add(egui::Slider::new(&mut self.seconds, 1.0..=8.0).step_by(0.5).suffix(" s"));
            ui.end_row();
            w::label(ui, "Resolution", "Wan 2.2 5B generates up to 720p; higher is upscaled from 720p");
            ui.vertical(|ui| {
                w::choice(
                    ui,
                    "res",
                    &mut self.res,
                    &[
                        ("480p", "480p - fast"),
                        ("720p", "720p - native maximum, slow on 6 GB"),
                        ("1080p", "1080p - 720p upscaled"),
                        ("1440p", "1440p - 720p upscaled"),
                        ("4k", "4K - 720p upscaled"),
                        ("custom", "custom long side"),
                    ],
                );
                if self.res == "custom" {
                    ui.add(egui::Slider::new(&mut self.size, 384..=1280).step_by(32.0).suffix(" px"));
                }
            });
            ui.end_row();
            w::label(ui, "Steps", "12-15 faster but blurrier");
            ui.add(egui::DragValue::new(&mut self.steps).range(4..=50));
            ui.end_row();
            w::label(ui, "Prompt strength", "cfg");
            ui.add(egui::Slider::new(&mut self.cfg, 1.0..=10.0));
            ui.end_row();
            w::label(ui, "Seed", "");
            w::seed(ui, &mut self.seed);
            ui.end_row();
            w::label(ui, "Brand kit", "optional brand_kit.json for logo/handle overlay");
            w::file(ui, &mut self.brand_kit, ("JSON", &["json"]), "brand_kit.json");
            ui.end_row();
            w::label(ui, "Output folder", "");
            w::folder(ui, &mut self.out, "default: img2video/out");
            ui.end_row();
        });
    }

    fn args(&self) -> Result<Vec<String>, String> {
        let d = Img2Video::default();
        let mut a = Vec::new();
        if self.backend != d.backend {
            opt(&mut a, "--backend", &self.backend);
        }
        if self.from_text {
            if self.text.trim().is_empty() {
                return Err("describe the clip".into());
            }
            opt(&mut a, "--text", &self.text.replace(['\r', '\n'], " "));
            flag(&mut a, "--exact", self.exact);
            if self.aspect != d.aspect {
                opt(&mut a, "--aspect", &self.aspect);
            }
        } else {
            required_file(&self.image, "a start image")?;
            a.push(self.image.trim().to_owned());
            each(&mut a, "--prompt", &self.prompts);
        }
        num(&mut a, "--count", self.count, d.count);
        num(&mut a, "--seconds", self.seconds, d.seconds);
        if self.res == "custom" {
            num(&mut a, "--size", self.size, d.size);
        } else {
            opt(&mut a, "--res", &self.res);
        }
        num(&mut a, "--steps", self.steps, d.steps);
        num(&mut a, "--cfg", self.cfg, d.cfg);
        if let Some(s) = self.seed {
            a.extend(["--seed".into(), s.to_string()]);
        }
        opt(&mut a, "--brand-kit", &self.brand_kit);
        opt(&mut a, "--out", &self.out);
        Ok(a)
    }

    fn needs(&self, llm: &Llm) -> Needs {
        let mut n = Needs::default();
        let written = if self.from_text { u32::from(self.exact) * self.count } else { filled(&self.prompts).len() as u32 };
        if written < self.count {
            n.llm(llm);
        }
        if self.backend != "blender" {
            n.comfy(WAN5B);
        }
        n
    }

    fn out_dir(&self, root: &Path) -> PathBuf {
        out_or(&self.out, root.join("img2video").join("out"))
    }

    fn drop_files(&mut self, files: Vec<PathBuf>) {
        if let Some(f) = files.into_iter().next() {
            self.from_text = false;
            self.image = f.display().to_string();
        }
    }

    fn profiles(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("Fast / Low VRAM", "480p, 2s, 12 steps, 1 clip"),
            ("Balanced", "480p, 3s, 20 steps"),
            ("Quality", "720p, 4s, 20 steps"),
            ("Blender draft", "Blender backend, 480p, 3s"),
        ]
    }

    fn apply_profile(&mut self, name: &str) -> bool {
        match name {
            "Fast / Low VRAM" => { self.backend = "wan".into(); self.res = "480p".into(); self.seconds = 2.0; self.steps = 12; self.count = 1; self.cfg = 5.0; true }
            "Balanced" => { self.backend = "wan".into(); self.res = "480p".into(); self.seconds = 3.0; self.steps = 20; self.count = 1; self.cfg = 5.0; true }
            "Quality" => { self.backend = "wan".into(); self.res = "720p".into(); self.seconds = 4.0; self.steps = 20; self.count = 1; self.cfg = 5.0; true }
            "Blender draft" => { self.backend = "blender".into(); self.res = "480p".into(); self.seconds = 3.0; self.count = 1; true }
            _ => false,
        }
    }

    fn preflight(&self, llm: &Llm, models: &crate::models::Models) -> Vec<String> {
        let mut w = Vec::new();
        if self.backend == "blender" {
            return w;
        }
        let res = if self.res == "custom" { format!("{}px", self.size) } else { self.res.clone() };
        if self.res == "720p" || self.res == "1080p" || self.res == "1440p" || self.res == "4k" {
            w.push(format!("Wan 2.2 5B generates natively up to 720p; {res} may be slow or upscaled and can need ~6+ GB VRAM."));
        }
        if self.seconds > 4.0 {
            w.push(format!("{}s clips need more VRAM/time; on 6 GB VRAM keep clips around 3-4s.", self.seconds));
        }
        if self.count > 2 {
            w.push(format!("{} clips queued - each is a separate generation.", self.count));
        }
        let needs = self.needs(llm);
        let missing: Vec<String> = needs.models.iter().filter(|m| !models.status(m).usable()).cloned().collect();
        if !missing.is_empty() {
            w.push(format!("Missing models: {}", missing.join(", ")));
        }
        let _ = models;
        w
    }

    fn prompts_for_history(&self) -> Vec<String> {
        if self.from_text {
            let t = self.text.trim();
            if t.is_empty() { Vec::new() } else { vec![t.to_string()] }
        } else {
            self.prompts.iter().map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect()
        }
    }

    fn apply_history_prompt(&mut self, prompt: &str) -> bool {
        if self.from_text {
            self.text = prompt.to_string();
        } else {
            if self.prompts.is_empty() { self.prompts.push(prompt.to_string()); }
            else { self.prompts[0] = prompt.to_string(); }
        }
        true
    }
}

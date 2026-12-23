use std::path::{Path, PathBuf};

use eframe::egui;
use serde::{Deserialize, Serialize};

use super::widgets as w;
use super::{FLUX1, Flow, Llm, Needs, flag, num, opt, out_or, required_file};
use crate::icons;
use crate::jobs;
use crate::ui;

const SCRIPTS: (&str, &[&str]) = ("Sketch script", &["json"]);
const CHARACTERS_TIP: &str = "empty = the LLM picks 2-3 fitting leaders; a picture (e.g. from the Characters flow) is used instead of a caricature; personality (how they talk and act) shapes the dialogue, voice and animation";
/// Models of the GPU voice engines in models.json (`--voice-engine hf` / `breeze`).
const AUDIO8: &[&str] = &["audio8-config", "audio8-generation-config", "audio8-model", "audio8-codec",
    "audio8-tokenizer", "audio8-tokenizer-config", "audio8-special-tokens", "audio8-preprocessor",
    "audio8-processor-config", "audio8-configuration", "audio8-modeling", "audio8-modeling-codec",
    "audio8-processing"];
const BREEZE: &[&str] = &["breeze-config", "breeze-generation-config", "breeze-index", "breeze-model1",
    "breeze-model2", "breeze-audio-tokenizer", "breeze-audio-config", "breeze-tokenizer", "breeze-tokenizer-config",
    "breeze-special-tokens"];

/// Flow 12: political comedy cartoon sketches (comedy/make_comedy.py).
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Comedy {
    from_script: bool,
    topic: String,
    script: String,
    cast: Vec<String>,
    /// Optional picture per character, aligned with `cast` (empty = none).
    cast_images: Vec<String>,
    /// Optional personality per character, aligned with `cast` (e.g. "boastful, repeats himself").
    cast_personality: Vec<String>,
    /// --save-cast: keep the sketch's characters (with their voices) in the library.
    save_cast: bool,
    new_backgrounds: bool,
    #[serde(default)]
    force_rerender: bool,
    /// comedy/library/characters.json, re-read when the file changes.
    #[serde(skip)]
    library: Library,
    lang: String,
    seconds: u32,
    write_only: bool,
    preview: bool,
    format: String,
    draw_missing: bool,
    use_screenshots: bool,
    limbs: bool,
    art: String,
    music: String,
    subtitles: bool,
    end_card: bool,
    handle: String,
    #[serde(default)]
    brand_kit: String,
    voice_engine: String,
    /// --tts-model: which Hugging Face TTS checkpoint --voice-engine hf runs.
    tts_model: String,
    workers: u32,
    seed: Option<i64>,
    out: String,
    #[serde(default)]
    rig_name: String,
    #[serde(default)]
    rig_json: String,
    #[serde(default)]
    rig_status: String,
    #[serde(skip)]
    timeline_script: Option<serde_json::Value>,
    #[serde(skip)]
    timeline_status: String,
    #[serde(default)]
    rerender_scenes: String,
    #[serde(skip)]
    timeline_selected_scene: Option<usize>,
}

impl Default for Comedy {
    fn default() -> Self {
        Self {
            from_script: false,
            topic: String::new(),
            script: String::new(),
            cast: Vec::new(),
            cast_images: Vec::new(),
            cast_personality: Vec::new(),
            save_cast: false,
            new_backgrounds: false,
            force_rerender: false,
            library: Library::default(),
            lang: "English".into(),
            seconds: 60,
            write_only: false,
            preview: true,
            format: "landscape".into(),
            draw_missing: true,
            use_screenshots: false,
            limbs: false,
            art: "raster".into(),
            music: "auto".into(),
            subtitles: true,
            end_card: true,
            handle: String::new(),
            brand_kit: String::new(),
            voice_engine: "auto".into(),
            tts_model: String::new(),
            workers: 0,
            seed: None,
            out: String::new(),
            rig_name: String::new(),
            rig_json: String::new(),
            rig_status: String::new(),
            timeline_script: None,
            timeline_status: String::new(),
            rerender_scenes: String::new(),
            timeline_selected_scene: None,
        }
    }
}

impl Flow for Comedy {
    fn title(&self) -> &'static str {
        "Comedy sketch"
    }
    fn blurb(&self) -> &'static str {
        "Topic -> LLM-written political comedy cartoon (freeonis style) with the caricatures/objects of flows 7/8, \
         local voices, cuts, explosions and subtitles. Preview 480p 30 fps, final 1080p 60 fps."
    }
    fn script(&self) -> &'static str {
        "comedy/make_comedy.py"
    }

    fn ui(&mut self, ui: &mut egui::Ui, root: &Path) {
        w::form(ui, "comedy", |ui| {
            w::label(ui, "Sketch", "write a new one, or render a script.json written earlier (edit it in between)");
            ui.horizontal(|ui| {
                ui.radio_value(&mut self.from_script, false, "new from a topic");
                ui.radio_value(&mut self.from_script, true, "existing script.json");
            });
            ui.end_row();
            if self.from_script {
                w::label(ui, "Script", "comedy/out/<title>/script.json");
                w::file(ui, &mut self.script, SCRIPTS, "script.json");
                ui.end_row();
            } else {
                w::label(ui, "Topic", "what the sketch is about");
                ui.add(
                    egui::TextEdit::multiline(&mut self.topic)
                        .desired_rows(2)
                        .hint_text("e.g. Putin explains why the refineries keep burning"),
                );
                ui.end_row();
                w::label(ui, "Characters", CHARACTERS_TIP);
                self.cast_rows(ui, root);
                ui.end_row();
                w::label(ui, "Language", "Kokoro voices: English, Spanish, French, Italian, Portuguese, Hindi, Japanese, Chinese; others use the Windows voices (Audio8-TTS below covers 23 languages, incl. German)");
                w::language(ui, "comedy-lang", &mut self.lang);
                ui.end_row();
                w::label(ui, "Length", "rough target");
                ui.add(egui::DragValue::new(&mut self.seconds).range(15..=300).suffix(" s"));
                ui.end_row();
                w::label(ui, "Only write", "stop after script.json/script.txt, to edit it before rendering");
                ui.checkbox(&mut self.write_only, "only write the script");
                ui.end_row();
            }
            w::label(ui, "Quality", "check the timing in the preview, then render the final video from its script.json");
            ui.horizontal(|ui| {
                ui.radio_value(&mut self.preview, true, "preview 480p 30 fps (fast)");
                ui.radio_value(&mut self.preview, false, "final 1080p 60 fps");
            });
            ui.end_row();
            w::label(ui, "Format", "");
            w::choice(
                ui,
                "comedy-format",
                &mut self.format,
                &[("landscape", "landscape 16:9 (YouTube)"), ("vertical", "vertical 9:16 (Shorts/Reels)")],
            );
            ui.end_row();
            w::label(ui, "Drawings", "missing caricatures/objects/backgrounds are drawn with FLUX.1 (about 1 min each), else placeholders");
            ui.vertical(|ui| {
                ui.checkbox(&mut self.draw_missing, "draw missing ones in ComfyUI");
                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.new_backgrounds, "draw the backgrounds again")
                        .on_hover_text("a place's background is drawn once and reused by every sketch; this replaces the saved ones");
                    ui.checkbox(&mut self.force_rerender, "force full rerender")
                        .on_hover_text("ignore cached scene renders and render every scene again (slower, but useful after renderer changes)");
                    let scenes = root.join("comedy").join("library").join("scenes");
                    if scenes.is_dir()
                        && ui::button(ui, icons::FOLDER_OPEN, "saved backgrounds")
                            .on_hover_text("one picture per place - put your own picture there to use it instead")
                            .clicked()
                    {
                        jobs::open_dir(&scenes);
                    }
                });
                ui.checkbox(&mut self.use_screenshots, "use flow 6 screenshots (the channel's own designs - not for publishing)");
            });
            ui.end_row();
            w::label(ui, "Drawings as", "SVG: an existing .svg next to a drawing is used, else it is traced once and cached");
            w::choice(
                ui,
                "comedy-art",
                &mut self.art,
                &[("raster", "raster bitmaps (default)"), ("svg", "SVG vectors (sharp zooms, slower render)")],
            );
            ui.end_row();
            w::label(ui, "Music", "quiet bed, ducks under the dialogue; auto = a mood per scene picked by the LLM");
            w::choice(
                ui,
                "comedy-music",
                &mut self.music,
                &[("auto", "auto (fits each scene)"), ("calm", "calm"), ("funny", "bouncy"), ("none", "none")],
            );
            ui.end_row();
            w::label(ui, "Extras", "");
            ui.vertical(|ui| {
                ui.checkbox(&mut self.subtitles, "subtitles");
                ui.checkbox(&mut self.end_card, "end card (title + subscribe)");
            });
            ui.end_row();
            w::label(ui, "Animation", "splits each cutout at the neck automatically, no extra drawings needed");
            ui.checkbox(&mut self.limbs, "head moves independently (nod/bob while talking)");
            ui.end_row();
            w::label(ui, "Channel name", "shown top right");
            ui.add(egui::TextEdit::singleline(&mut self.handle).hint_text("e.g. @mychannel"));
            ui.end_row();
            w::label(ui, "Brand kit", "optional brand_kit.json from Brand Kit flow - applies handle/outro/CI defaults");
            w::file(ui, &mut self.brand_kit, ("JSON", &["json"]), "brand_kit.json");
            ui.end_row();
        });
        egui::CollapsingHeader::new("Advanced").show(ui, |ui| {
            w::form(ui, "comedy-adv", |ui| {
                w::label(ui, "Voices", "auto = Kokoro (CPU) for English/Spanish/French/Italian/Portuguese/Hindi/Japanese/Chinese, else the Windows voices; the GPU models give every character a timbre of its own");
                w::choice(
                    ui,
                    "comedy-voice",
                    &mut self.voice_engine,
                    &[("auto", "auto"), ("kokoro", "Kokoro-82M"), ("sapi", "Windows voices"),
                      ("hf", "Audio8-TTS (GPU, 23 languages)"), ("breeze", "Breeze TTS 2 (12 GB GPU)")],
                );
                ui.end_row();
                if self.voice_engine == "hf" {
                    w::label(ui, "Voice model", "empty = Audio8-TTS-Realistic-Air; any Hugging Face repo id of a transformers text-to-speech model works too and downloads itself into the models folder");
                    ui.add(egui::TextEdit::singleline(&mut self.tts_model).hint_text("Audio8-TTS-Realistic-Air"));
                    ui.end_row();
                }
                w::label(ui, "Render workers", "0 = half the CPU threads (max 6)");
                ui.add(egui::DragValue::new(&mut self.workers).range(0..=16));
                ui.end_row();
                w::label(ui, "Seed", "drawings and backgrounds");
                w::seed(ui, &mut self.seed);
                ui.end_row();
                w::label(ui, "Output folder", "");
                w::folder(ui, &mut self.out, "default: comedy/out");
                ui.end_row();
            });
        });
        self.character_lab(ui, root);
        self.timeline_panel(ui, root);
    }


    fn args(&self) -> Result<Vec<String>, String> {
        let d = Comedy::default();
        let mut a = Vec::new();
        if self.from_script {
            required_file(&self.script, "a script.json")?;
            opt(&mut a, "--script", &self.script);
        } else {
            if self.topic.trim().is_empty() {
                return Err("enter a topic".into());
            }
            opt(&mut a, "--topic", &self.topic.replace(['\r', '\n'], " "));
            for (i, name) in self.cast.iter().enumerate() {
                let name = name.trim();
                if name.is_empty() {
                    continue;
                }
                let picture = self.cast_images.get(i).map(|p| p.trim()).filter(|p| !p.is_empty());
                let value = picture.map_or_else(|| name.to_owned(), |p| format!("{name}={p}"));
                a.extend(["--cast".into(), value]);
            }
            for (i, name) in self.cast.iter().enumerate() {
                let name = name.trim();
                let personality = self.cast_personality.get(i).map(|p| p.replace(['\r', '\n'], " ")).unwrap_or_default();
                let personality = personality.trim();
                if name.is_empty() || personality.is_empty() {
                    continue;
                }
                a.extend(["--personality".into(), format!("{name}={personality}")]);
            }
            opt(&mut a, "--lang", &self.lang);
            num(&mut a, "--seconds", self.seconds, d.seconds);
            flag(&mut a, "--write-only", self.write_only);
        }
        flag(&mut a, "--save-cast", self.save_cast);
        flag(&mut a, "--new-backgrounds", self.new_backgrounds && self.draw_missing);
        flag(&mut a, "--force-rerender", self.force_rerender);
        opt(&mut a, "--rerender-scenes", &self.rerender_scenes);
        flag(&mut a, "--preview", self.preview);
        if self.format != d.format {
            opt(&mut a, "--format", &self.format);
        }
        flag(&mut a, "--no-generate", !self.draw_missing);
        flag(&mut a, "--use-screenshots", self.use_screenshots);
        flag(&mut a, "--limbs", self.limbs);
        if self.art != d.art {
            opt(&mut a, "--art", &self.art);
        }
        if self.music != d.music {
            opt(&mut a, "--music", &self.music);
        }
        flag(&mut a, "--no-subtitles", !self.subtitles);
        flag(&mut a, "--no-end-card", !self.end_card);
        opt(&mut a, "--handle", &self.handle);
        opt(&mut a, "--brand-kit", &self.brand_kit);
        if self.voice_engine != d.voice_engine {
            opt(&mut a, "--voice-engine", &self.voice_engine);
        }
        if self.voice_engine == "hf" && !self.tts_model.trim().is_empty() {
            opt(&mut a, "--tts-model", self.tts_model.trim());
        }
        if self.workers > 0 {
            a.extend(["--workers".into(), self.workers.to_string()]);
        }
        if let Some(s) = self.seed {
            a.extend(["--seed".into(), s.to_string()]);
        }
        opt(&mut a, "--out", &self.out);
        Ok(a)
    }

    fn needs(&self, llm: &Llm) -> Needs {
        let mut n = Needs::default();
        if !self.from_script {
            n.llm(llm);
        }
        if !(self.write_only && !self.from_script) {
            match self.voice_engine.as_str() {
                "sapi" => {}
                "breeze" => n.models.extend(BREEZE.iter().map(|m| m.to_string())),
                "hf" if self.tts_model.trim().is_empty() => {
                    n.models.extend(AUDIO8.iter().map(|m| m.to_string()));
                }
                // any other Hugging Face id downloads itself into the models folder
                "hf" => {}
                _ => n.models.extend(["kokoro-onnx".to_string(), "kokoro-voices".to_string()]),
            }
        }
        if self.draw_missing && !(self.write_only && !self.from_script) {
            n.comfy(FLUX1);
        }
        n
    }

    fn out_dir(&self, root: &Path) -> PathBuf {
        if self.from_script
            && let Some(dir) = Path::new(self.script.trim()).parent().filter(|p| p.is_dir())
        {
            return dir.to_path_buf();
        }
        out_or(&self.out, root.join("comedy").join("out"))
    }

    fn drop_files(&mut self, files: Vec<PathBuf>) {
        if let Some(f) = files.into_iter().find(|f| f.extension().is_some_and(|e| e.eq_ignore_ascii_case("json"))) {
            self.script = f.display().to_string();
            self.from_script = true;
        }
    }

    fn profiles(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("Fast / Low VRAM", "Shorter sketch, 720p, lower overhead"),
            ("Balanced", "Default sketch settings"),
            ("Quality", "1080p, longer sketch"),
        ]
    }

    fn apply_profile(&mut self, name: &str) -> bool {
        match name {
            "Fast / Low VRAM" => { self.seconds = 30; self.preview = true; true }
            "Balanced" => { self.seconds = 45; self.preview = true; true }
            "Quality" => { self.seconds = 60; self.preview = false; true }
            _ => false,
        }
    }

    fn preflight(&self, llm: &Llm, models: &crate::models::Models) -> Vec<String> {
        let mut w = super::model_preflight(&self.needs(llm), models);
        if !self.preview {
            w.push("Final 1080p/60fps render can take significantly longer and use more disk.".into());
        }
        w
    }
}

impl Comedy {
    fn timeline_panel(&mut self, ui: &mut egui::Ui, root: &Path) {
        egui::CollapsingHeader::new(egui::RichText::new("Scene Timeline / Project").strong())
            .default_open(false)
            .show(ui, |ui| {
                ui.label(egui::RichText::new("Edit scenes/beats, reorder, and selectively rerender segments. Rendering reuses unchanged scene chunks by hash.").small().color(ui.visuals().weak_text_color()));
                let script_path = if self.from_script && !self.script.trim().is_empty() { PathBuf::from(self.script.trim()) } else { root.join("comedy").join("out").join("script.json") };
                ui.horizontal(|ui| {
                    if ui.small_button("Load script").clicked() {
                        match std::fs::read_to_string(&script_path).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()) {
                            Some(v) => { self.timeline_script = Some(v); self.timeline_status = format!("Loaded {}", script_path.display()); self.timeline_selected_scene = None; }
                            None => { self.timeline_status = format!("Could not load {}", script_path.display()); }
                        }
                    }
                    if ui.small_button("Save script").clicked()
                        && let Some(v) = &self.timeline_script {
                        if let Some(parent) = script_path.parent() { let _ = std::fs::create_dir_all(parent); }
                        match std::fs::write(&script_path, serde_json::to_string_pretty(v).unwrap_or_default()) {
                            Ok(_) => self.timeline_status = format!("Saved {}", script_path.display()),
                            Err(e) => self.timeline_status = format!("Save failed: {e}"),
                        }
                    }
                    if ui.small_button("Open folder").clicked()
                        && let Some(p) = script_path.parent() { crate::jobs::open_dir(p); }
                    ui.label(egui::RichText::new(script_path.display().to_string()).small().weak());
                });
                ui.horizontal(|ui| {
                    ui.label("Rerender scenes");
                    ui.add(egui::TextEdit::singleline(&mut self.rerender_scenes).desired_width(120.0).hint_text("1,3-4"));
                    if ui.small_button("Clear").clicked() { self.rerender_scenes.clear(); }
                });
                if !self.timeline_status.is_empty() { ui.label(egui::RichText::new(&self.timeline_status).small()); }

                let mut move_up = None::<usize>;
                let mut move_down = None::<usize>;
                let mut delete_scene = None::<usize>;
                let mut add_scene = false;
                let mut toggle_rerender = None::<usize>;
                let mut selected = self.timeline_selected_scene;

                if let Some(script) = self.timeline_script.as_mut() {
                    let scenes_len = script.get("scenes").and_then(|s| s.as_array()).map(|a| a.len()).unwrap_or(0);
                    if scenes_len == 0 { ui.label(egui::RichText::new("No scenes in script.").weak()); }
                    for i in 0..scenes_len {
                        let (kind, label, mood, beats_n) = {
                            let sc = &script["scenes"][i];
                            (
                                sc.get("kind").and_then(|v| v.as_str()).unwrap_or("?").to_string(),
                                sc.get("label").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                                sc.get("mood").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                                sc.get("beats").and_then(|v| v.as_array()).map(|a| a.len()).unwrap_or(0),
                            )
                        };
                        let is_sel = selected == Some(i);
                        ui.group(|ui| {
                            ui.horizontal(|ui| {
                                if ui.selectable_label(is_sel, format!("#{}", i+1)).clicked() { selected = Some(i); }
                                ui.label(format!("{kind}: {label}"));
                                if !mood.is_empty() { ui.label(egui::RichText::new(mood).small().weak()); }
                                ui.label(egui::RichText::new(format!("{beats_n} beats")).small().weak());
                                if i>0 && ui.small_button("Up").clicked() { move_up = Some(i); }
                                if i+1<scenes_len && ui.small_button("Down").clicked() { move_down = Some(i); }
                                if ui.small_button("Rerender").clicked() { toggle_rerender = Some(i); }
                                if ui.small_button("Delete").clicked() { delete_scene = Some(i); }
                            });
                        });
                    }
                    if ui.small_button("+ Add scene").clicked() { add_scene = true; }

                    // Beat-level editor
                    if let Some(si) = selected.filter(|i| *i < scenes_len) {
                        ui.add_space(4.0);
                        ui.separator();
                        ui.label(egui::RichText::new(format!("Beat editor - scene #{}", si+1)).strong());
                        // scene fields
                        let (mut kind, mut label, mut mood) = {
                            let sc = &script["scenes"][si];
                            (
                                sc.get("kind").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                                sc.get("label").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                                sc.get("mood").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                            )
                        };
                        ui.horizontal(|ui| { ui.label("Kind"); ui.text_edit_singleline(&mut kind); ui.label("Mood"); ui.text_edit_singleline(&mut mood); });
                        ui.horizontal(|ui| { ui.label("Label"); ui.add(egui::TextEdit::singleline(&mut label).desired_width(320.0)); });
                        if let Some(sc) = script["scenes"].get_mut(si).and_then(|v| v.as_object_mut()) {
                            sc.insert("kind".into(), serde_json::Value::String(kind));
                            sc.insert("label".into(), serde_json::Value::String(label));
                            sc.insert("mood".into(), serde_json::Value::String(mood));
                        }

                        let beats_len = script["scenes"][si].get("beats").and_then(|b| b.as_array()).map(|a| a.len()).unwrap_or(0);
                        let mut del_beat = None::<usize>;
                        let mut add_beat = false;
                        for bi in 0..beats_len {
                            let beat = script["scenes"][si]["beats"][bi].clone();
                            let mut who = beat.get("who").and_then(|v| v.as_str()).unwrap_or("").to_string();
                            let mut say = beat.get("say").and_then(|v| v.as_str()).unwrap_or("").to_string();
                            let mut doact = beat.get("do").and_then(|v| v.as_str()).unwrap_or("").to_string();
                            let mut pause = beat.get("pause").and_then(|v| v.as_f64()).unwrap_or(0.0).to_string();
                            let mut face = beat.get("face").and_then(|v| v.as_str()).unwrap_or("").to_string();
                            ui.group(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(format!("Beat {}", bi+1)).small().strong());
                                    if ui.small_button("Delete").clicked() { del_beat = Some(bi); }
                                });
                                ui.horizontal(|ui| { ui.label("Who"); ui.add(egui::TextEdit::singleline(&mut who).desired_width(120.0)); ui.label("Face"); ui.add(egui::TextEdit::singleline(&mut face).desired_width(100.0)); ui.label("Pause"); ui.add(egui::TextEdit::singleline(&mut pause).desired_width(50.0)); });
                                ui.horizontal(|ui| { ui.label("Say"); ui.add(egui::TextEdit::singleline(&mut say).desired_width(300.0)); });
                                ui.horizontal(|ui| { ui.label("Do"); ui.add(egui::TextEdit::singleline(&mut doact).desired_width(300.0)); });
                            });
                            if let Some(b) = script["scenes"][si]["beats"].get_mut(bi).and_then(|v| v.as_object_mut()) {
                                if who.trim().is_empty() { b.remove("who"); } else { b.insert("who".into(), serde_json::Value::String(who.trim().to_string())); }
                                if say.trim().is_empty() { b.remove("say"); } else { b.insert("say".into(), serde_json::Value::String(say)); }
                                if doact.trim().is_empty() { b.remove("do"); } else { b.insert("do".into(), serde_json::Value::String(doact.trim().to_string())); }
                                if face.trim().is_empty() { b.remove("face"); } else { b.insert("face".into(), serde_json::Value::String(face.trim().to_string())); }
                                if let Ok(pv) = pause.trim().parse::<f64>() { if pv > 0.0 { b.insert("pause".into(), serde_json::json!(pv)); } else { b.remove("pause"); } }
                            }
                        }
                        if ui.small_button("+ Add beat").clicked() { add_beat = true; }
                        if let Some(bi) = del_beat
                            && let Some(arr) = script["scenes"][si].get_mut("beats").and_then(|v| v.as_array_mut())
                            && bi < arr.len() { arr.remove(bi); self.timeline_status = "Beat deleted (not saved yet).".into(); }
                        if add_beat
                            && let Some(arr) = script["scenes"][si].get_mut("beats").and_then(|v| v.as_array_mut()) {
                            arr.push(serde_json::json!({"who":"","say":""}));
                            self.timeline_status = "Beat added (not saved yet).".into();
                        }
                    }
                } else {
                    ui.label(egui::RichText::new("Load a script.json to view scene timeline.").small().weak());
                }

                // apply actions
                if let Some(i) = move_up
                    && let Some(scenes) = self.timeline_script.as_mut().and_then(|s| s.get_mut("scenes")).and_then(|s| s.as_array_mut()) {
                    scenes.swap(i, i-1); self.timeline_status = "Scene moved up (not saved yet).".into();
                    selected = Some(i-1);
                }
                if let Some(i) = move_down
                    && let Some(scenes) = self.timeline_script.as_mut().and_then(|s| s.get_mut("scenes")).and_then(|s| s.as_array_mut()) {
                    scenes.swap(i, i+1); self.timeline_status = "Scene moved down (not saved yet).".into();
                    selected = Some(i+1);
                }
                if let Some(i) = delete_scene
                    && let Some(scenes) = self.timeline_script.as_mut().and_then(|s| s.get_mut("scenes")).and_then(|s| s.as_array_mut())
                    && i < scenes.len() { scenes.remove(i); self.timeline_status = "Scene deleted (not saved yet).".into(); selected = None; }
                if add_scene {
                    if let Some(scenes) = self.timeline_script.as_mut().and_then(|s| s.get_mut("scenes")).and_then(|s| s.as_array_mut()) {
                        scenes.push(serde_json::json!({"kind":"dialogue","label":"New scene","mood":"neutral","beats":[{"who":"","say":""}]}));
                        selected = Some(scenes.len()-1);
                        self.timeline_status = "Scene added (not saved yet).".into();
                    } else if self.timeline_script.is_none() {
                        self.timeline_script = Some(serde_json::json!({"scenes":[{"kind":"dialogue","label":"New scene","mood":"neutral","beats":[{"who":"","say":""}]}]}));
                        selected = Some(0);
                    }
                }
                if let Some(i) = toggle_rerender {
                    // toggle scene number in rerender_scenes string
                    let mut nums: Vec<usize> = self.rerender_scenes.replace(';', ",").split(',').filter_map(|p| p.trim().parse::<usize>().ok()).collect();
                    let n = i + 1;
                    if let Some(pos) = nums.iter().position(|x| *x == n) { nums.remove(pos); } else { nums.push(n); nums.sort(); nums.dedup(); }
                    self.rerender_scenes = nums.into_iter().map(|n| n.to_string()).collect::<Vec<_>>().join(",");
                    self.timeline_status = format!("Rerender scenes: {}", if self.rerender_scenes.is_empty() { "none".into() } else { self.rerender_scenes.clone() });
                }
                self.timeline_selected_scene = selected;
            });
    }

    fn character_lab(&mut self, ui: &mut egui::Ui, root: &Path) {
        egui::CollapsingHeader::new(egui::RichText::new("Character Lab A� Mouth Test & Rig").strong())
            .default_open(false)
            .show(ui, |ui| {
                ui.label(egui::RichText::new("Detect face/mouth anchors, save rig metadata, edit character manifest (voice/tags), and preview mouth animation.").small().color(ui.visuals().weak_text_color()));
                ui.add_space(6.0);
                let mut names: Vec<String> = self.cast.iter().map(|n| n.trim().to_string()).filter(|n| !n.is_empty()).collect();
                if names.is_empty() { names.push("(add a cast character first)".into()); }
                if self.rig_name.trim().is_empty() { self.rig_name = names[0].clone(); }
                ui.horizontal(|ui| {
                    ui.label("Character");
                    egui::ComboBox::from_id_salt("rig-char").selected_text(self.rig_name.clone()).show_ui(ui, |ui| {
                        for n in &names { ui.selectable_value(&mut self.rig_name, n.clone(), n); }
                    });
                    if ui::button(ui, icons::REFRESH, "Detect rig").clicked() { self.detect_rig(root); }
                    if ui::button(ui, icons::FOLDER_OPEN, "Load saved rig").clicked() {
                        if let Some(rig) = self.library.get_rig(&self.rig_name) { self.rig_json = serde_json::to_string_pretty(&rig).unwrap_or_default(); self.rig_status = format!("Loaded saved rig for {}.", self.rig_name); } else { self.rig_status = "No saved rig for this character.".into(); }
                    }
                    if ui::button(ui, icons::CONTENT_SAVE_OUTLINE, "Save rig to library").clicked() { self.save_rig_to_library(); }
                    if ui.small_button("Export library").clicked()
                        && let Some(p) = self.library.export_to() { self.rig_status = format!("Exported library to {}", p.display()); }
                    if ui.small_button("Import library").clicked()
                        && let Some(n) = self.library.import_from() { self.rig_status = format!("Imported/merged {n} new characters into library."); }
                });

                // Richer manifest/voice/tags UI
                let char_name = self.rig_name.trim().to_string();
                if !char_name.is_empty() && char_name != "(add a cast character first)" {
                    if self.library.position(&char_name).is_none() {
                        if ui.small_button("Create library entry for this character").clicked() {
                            let (img, personality) = self.cast.iter().enumerate().find(|(_, n)| same(n, &char_name))
                                .map(|(i, _)| (self.cast_images.get(i).cloned().unwrap_or_default(), self.cast_personality.get(i).cloned().unwrap_or_default()))
                                .unwrap_or_default();
                            self.library.keep(&char_name, img.trim(), personality.trim());
                        }
                    } else {
                        ui.group(|ui| {
                            ui.label(egui::RichText::new("Character manifest").small().strong());
                            let mut voice = self.library.field(&char_name, "voice");
                            let mut tags = self.library.field(&char_name, "tags");
                            let mut notes = self.library.field(&char_name, "notes");
                            ui.horizontal(|ui| { ui.label("Voice"); ui.add(egui::TextEdit::singleline(&mut voice).desired_width(140.0).hint_text("e.g. am_onyx")); ui.label("Tags"); ui.add(egui::TextEdit::singleline(&mut tags).desired_width(180.0).hint_text("politician, male, angry")); });
                            ui.horizontal(|ui| { ui.label("Notes"); ui.add(egui::TextEdit::singleline(&mut notes).desired_width(360.0).hint_text("manifest notes")); });
                            if ui.small_button("Save manifest fields").clicked() {
                                self.library.set_field(&char_name, "voice", &voice);
                                self.library.set_field(&char_name, "tags", &tags);
                                self.library.set_field(&char_name, "notes", &notes);
                                self.rig_status = format!("Saved manifest fields for {char_name}.");
                            }
                        });
                    }
                }

                if !self.rig_status.is_empty() { ui.label(egui::RichText::new(&self.rig_status).small()); }
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let img_path = self.cast.iter().enumerate().find(|(_, n)| same(n, &self.rig_name)).and_then(|(i, _)| self.cast_images.get(i)).map(|s| s.trim().to_string()).unwrap_or_default();
                    if !img_path.is_empty() && Path::new(&img_path).is_file() {
                        let uri = format!("file://{}", img_path.replace('\\',"/"));
                        ui.vertical(|ui| {
                            ui.add(egui::Image::new(uri).fit_to_exact_size(egui::vec2(220.0, 220.0)).corner_radius(6.0));
                            ui.label(egui::RichText::new(img_path).small().weak());
                        });
                    }
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new("Rig JSON (editable)").strong());
                        ui.add(egui::TextEdit::multiline(&mut self.rig_json).desired_rows(8).desired_width(420.0).font(egui::TextStyle::Monospace));
                        ui.label(egui::RichText::new("Tip: adjust face/mouth arrays [x0,y0,x1,y1] or mouth [cx,cy,w] as fractions of the cropped drawing.").small().weak());

                        // Live animated mouth-test playback
                        let play_id = ui.scope_id().with("mouth-play");
                        let mut playing = ui.data(|d| d.get_temp::<bool>(play_id)).unwrap_or(false);
                        ui.horizontal(|ui| {
                            if ui.button(if playing { "Stop mouth test" } else { "Play mouth test" }).clicked() { playing = !playing; }
                            ui.label(egui::RichText::new("Live animated mouth preview from rig").small().weak());
                        });
                        ui.data_mut(|d| d.insert_temp(play_id, playing));
                        let (rect, _) = ui.allocate_exact_size(egui::vec2(220.0, 120.0), egui::Sense::hover());
                        let painter = ui.painter_at(rect);
                        painter.rect_filled(rect, 8.0, ui.visuals().extreme_bg_color);
                        let rig: serde_json::Value = serde_json::from_str(&self.rig_json).unwrap_or_else(|_| serde_json::json!({}));
                        let mouth = rig.get("mouth");
                        let (cx, cy, mw) = if let Some(a) = mouth.and_then(|m| m.as_array()) {
                            (a.first().and_then(|v| v.as_f64()).unwrap_or(0.5) as f32,
                             a.get(1).and_then(|v| v.as_f64()).unwrap_or(0.75) as f32,
                             a.get(2).and_then(|v| v.as_f64()).unwrap_or(0.2) as f32)
                        } else if let Some(o) = mouth.and_then(|m| m.as_object()) {
                            (o.get("cx").or_else(|| o.get("x")).and_then(|v| v.as_f64()).unwrap_or(0.5) as f32,
                             o.get("cy").or_else(|| o.get("y")).and_then(|v| v.as_f64()).unwrap_or(0.75) as f32,
                             o.get("w").or_else(|| o.get("width")).and_then(|v| v.as_f64()).unwrap_or(0.2) as f32)
                        } else { (0.5, 0.75, 0.2) };
                        let t = ui.input(|i| i.time);
                        let open = if playing { (t * 8.0).sin().abs() as f32 } else { 0.15 };
                        let center = rect.center();
                        let face_r = rect.height() * 0.35;
                        painter.circle_stroke(center, face_r, egui::Stroke::new(2.0, ui.visuals().text_color()));
                        // eyes
                        let eye_y = center.y - face_r * 0.25;
                        painter.circle_filled(egui::pos2(center.x - face_r*0.35, eye_y), 3.0, ui.visuals().text_color());
                        painter.circle_filled(egui::pos2(center.x + face_r*0.35, eye_y), 3.0, ui.visuals().text_color());
                        // mouth from rig, animated
                        let mx = rect.left() + rect.width() * cx.clamp(0.1,0.9);
                        let my = rect.top() + rect.height() * cy.clamp(0.2,0.95);
                        let mwp = rect.width() * mw.clamp(0.05,0.6);
                        let mh = (4.0 + open * 18.0).max(2.0);
                        let mouth_rect = egui::Rect::from_center_size(egui::pos2(mx, my.min(rect.bottom()-10.0)), egui::vec2(mwp, mh));
                        painter.rect_filled(mouth_rect, mh/2.0, egui::Color32::from_rgb(180, 60, 60));
                        painter.rect_stroke(mouth_rect, mh/2.0, egui::Stroke::new(1.0, ui.visuals().text_color()), egui::StrokeKind::Inside);
                        if playing { ui.ctx().request_repaint_after(std::time::Duration::from_millis(33)); }
                    });
                });
            });
    }

    fn detect_rig(&mut self, root: &Path) {
        let Some((i, _)) = self.cast.iter().enumerate().find(|(_, n)| same(n, &self.rig_name)) else {
            self.rig_status = "Select a cast character first.".into();
            return;
        };
        let image = self.cast_images.get(i).map(|s| s.trim().to_string()).unwrap_or_default();
        if image.is_empty() || !Path::new(&image).is_file() {
            self.rig_status = "Character has no picture file. Set a picture first.".into();
            return;
        }
        let py = root.join("ComfyUI_windows_portable").join("python_embeded").join("python.exe");
        let script = root.join("comedy").join("face_rig.py");
        let out = std::process::Command::new(if py.is_file() { py } else { PathBuf::from("python") })
            .arg(script)
            .arg(&image)
            .current_dir(root)
            .output();
        match out {
            Ok(o) if o.status.success() => {
                let txt = String::from_utf8_lossy(&o.stdout).trim().to_string();
                self.rig_json = txt;
                self.rig_status = format!("Rig detected for {}.", self.rig_name);
            }
            Ok(o) => {
                self.rig_status = format!("Rig detection failed: {}", String::from_utf8_lossy(&o.stderr).lines().last().unwrap_or("unknown error"));
            }
            Err(e) => self.rig_status = format!("Could not run face_rig.py: {e}"),
        }
    }

    fn save_rig_to_library(&mut self) {
        let name = self.rig_name.trim();
        if name.is_empty() { self.rig_status = "No character selected.".into(); return; }
        let rig: serde_json::Value = match serde_json::from_str(&self.rig_json) {
            Ok(v) => v,
            Err(e) => { self.rig_status = format!("Rig JSON invalid: {e}"); return; }
        };
        if self.library.position(name).is_none() {
            let (img, personality) = self.cast.iter().enumerate().find(|(_, n)| same(n, name))
                .map(|(i, _)| (self.cast_images.get(i).cloned().unwrap_or_default(), self.cast_personality.get(i).cloned().unwrap_or_default()))
                .unwrap_or_default();
            self.library.keep(name, img.trim(), personality.trim());
        }
        self.library.set_rig(name, rig);
        self.rig_status = format!("Saved rig for {} to character library.", name);
    }

    /// Character rows: name, optional picture (file or folder), remove; a personality line under each; then "add character".
    fn cast_rows(&mut self, ui: &mut egui::Ui, root: &Path) {
        self.cast_images.resize(self.cast.len(), String::new());
        self.cast_personality.resize(self.cast.len(), String::new());
        let start = root.join("characters").join("out");
        self.library.refresh(root);
        let mut remove = None;
        let (mut add, mut forget, mut keep) = (None, None, None);
        ui.vertical(|ui| {
            let saved = self.library.names();
            ui.horizontal(|ui| {
                let shown =
                    if saved.is_empty() { "no saved characters yet".to_owned() } else { format!("Add a saved character ({})", saved.len()) };
                ui.add_enabled_ui(!saved.is_empty(), |ui| {
                    egui::ComboBox::from_id_salt("comedy-library").selected_text(shown).width(230.0).show_ui(ui, |ui| {
                        for n in &saved {
                            ui.horizontal(|ui| {
                                if ui::tool(ui, icons::DELETE_OUTLINE, "delete this saved character").clicked() {
                                    forget = Some(n.clone());
                                }
                                let tip = "add to this sketch, with its picture and personality";
                                if ui.selectable_label(false, n).on_hover_text(tip).clicked() {
                                    add = Some(n.clone());
                                }
                            });
                        }
                    });
                });
                ui.checkbox(&mut self.save_cast, "save this sketch's characters").on_hover_text(
                    "after writing, keeps every character of the sketch with its picture, personality and voice -                      later sketches reuse them by name, so they look and sound the same",
                );
            });
            let rows = self.cast.iter_mut().zip(self.cast_images.iter_mut()).zip(self.cast_personality.iter_mut());
            for (i, ((name, image), personality)) in rows.enumerate() {
                ui.horizontal(|ui| {
                    ui.push_id(("cast", i), |ui| {
                        ui.add(egui::TextEdit::singleline(name).hint_text("e.g. Trump").desired_width(150.0));
                        if ui::button(ui, icons::FILE_SEARCH_OUTLINE, "picture").clicked()
                            && let Some(p) = pick_picture(&start)
                        {
                            *image = p;
                        }
                        if ui::button(ui, icons::FOLDER_SEARCH_OUTLINE, "folder").clicked()
                            && let Some(p) = pick_folder(&start)
                        {
                            *image = p;
                        }
                        if !image.is_empty() {
                            let shown = Path::new(image.as_str())
                                .file_name()
                                .map_or_else(|| image.clone(), |n| n.to_string_lossy().into_owned());
                            ui.add_sized(
                                [120.0, ui.spacing().interact_size.y],
                                egui::Label::new(shown).truncate(),
                            )
                            .on_hover_text(image.as_str());
                            if ui::tool(ui, icons::CLOSE, "clear picture").clicked() {
                                image.clear();
                            }
                        }
                        let tip = "save this character (picture, personality) for later sketches";
                        if !name.trim().is_empty() && self.library.get_rig(name.trim()).is_some() {
                            ui.label(egui::RichText::new("rig").small().color(crate::ui::green())).on_hover_text("Saved mouth/face rig in character library");
                        }
                        if !name.trim().is_empty() && ui::tool(ui, icons::CONTENT_SAVE_OUTLINE, tip).clicked() {
                            keep = Some(i);
                        }
                        if ui::tool(ui, icons::DELETE_OUTLINE, "remove character").clicked() {
                            remove = Some(i);
                        }
                    });
                });
                ui.horizontal(|ui| {
                    ui.push_id(("personality", i), |ui| {
                        ui.add_space(ui.spacing().indent);
                        ui.add(
                            egui::TextEdit::singleline(personality)
                                .hint_text("personality, e.g. boastful, repeats himself")
                                .desired_width(420.0),
                        );
                    });
                });
            }
            if ui::button(ui, icons::PLUS, "add character").clicked() {
                self.cast.push(String::new());
                self.cast_images.push(String::new());
                self.cast_personality.push(String::new());
            }
        });
        if let Some(i) = keep {
            self.library.keep(self.cast[i].trim(), self.cast_images[i].trim(), self.cast_personality[i].trim());
        }
        if let Some(i) = remove {
            self.cast.remove(i);
            self.cast_images.remove(i);
            self.cast_personality.remove(i);
        }
        if let Some(n) = forget {
            self.library.forget(&n);
        }
        if let Some(n) = add
            && let Some((image, personality)) = self.library.get(&n)
        {
            // an empty row or the same name is filled in, else a new row
            let i = self.cast.iter().position(|c| c.trim().is_empty() || same(c, &n)).unwrap_or_else(|| {
                self.cast.push(String::new());
                self.cast_images.push(String::new());
                self.cast_personality.push(String::new());
                self.cast.len() - 1
            });
            self.cast[i] = n;
            self.cast_images[i] = image;
            self.cast_personality[i] = personality;
        }
    }
}

fn same(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

type Entry = serde_json::Map<String, serde_json::Value>;

/// The saved characters of comedy/library.py (`{"characters": [{"name", "image", "personality", "voice", ...}]}`).
/// Only name, picture and personality are edited here; the other fields (voices) are kept as they are.
#[derive(Default)]
struct Library {
    file: PathBuf,
    modified: Option<std::time::SystemTime>,
    entries: Vec<Entry>,
}

impl Library {
    /// Reads the file again when it changed (a run with --save-cast writes it).
    fn refresh(&mut self, root: &Path) {
        let file = root.join("comedy").join("library").join("characters.json");
        let modified = std::fs::metadata(&file).and_then(|m| m.modified()).ok();
        if file == self.file && modified == self.modified {
            return;
        }
        self.entries = std::fs::read_to_string(&file).ok().map(|t| parse(&t)).unwrap_or_default();
        self.file = file;
        self.modified = modified;
    }

    fn names(&self) -> Vec<String> {
        self.entries.iter().filter_map(|e| e.get("name")?.as_str().map(str::to_owned)).collect()
    }

    fn position(&self, name: &str) -> Option<usize> {
        self.entries.iter().position(|e| e.get("name").and_then(|n| n.as_str()).is_some_and(|n| same(n, name)))
    }

    /// (picture, personality) of a saved character.
    fn get(&self, name: &str) -> Option<(String, String)> {
        let e = &self.entries[self.position(name)?];
        let text = |k: &str| e.get(k).and_then(|v| v.as_str()).unwrap_or_default().to_owned();
        Some((text("image"), text("personality")))
    }

    fn get_rig(&self, name: &str) -> Option<serde_json::Value> {
        let e = &self.entries[self.position(name)?];
        e.get("rig").cloned()
    }

    fn set_rig(&mut self, name: &str, rig: serde_json::Value) {
        let Some(i) = self.position(name) else { return; };
        self.entries[i].insert("rig".into(), rig);
        self.write();
    }

    fn field(&self, name: &str, key: &str) -> String {
        self.position(name).and_then(|i| self.entries[i].get(key)).and_then(|v| v.as_str()).unwrap_or_default().to_string()
    }

    fn set_field(&mut self, name: &str, key: &str, value: &str) {
        let Some(i) = self.position(name) else { return; };
        if value.trim().is_empty() { self.entries[i].remove(key); }
        else { self.entries[i].insert(key.into(), serde_json::Value::String(value.trim().to_string())); }
        self.write();
    }

    fn keep(&mut self, name: &str, image: &str, personality: &str) {
        let i = self.position(name).unwrap_or_else(|| {
            self.entries.push(Entry::new());
            self.entries.len() - 1
        });
        let e = &mut self.entries[i];
        e.insert("name".into(), name.into());
        for (k, v) in [("image", image), ("personality", personality)] {
            if v.is_empty() {
                e.remove(k);
            } else {
                e.insert(k.into(), v.into());
            }
        }
        self.write();
    }

    fn forget(&mut self, name: &str) {
        if let Some(i) = self.position(name) {
            self.entries.remove(i);
            self.write();
        }
    }

    fn export_to(&self) -> Option<PathBuf> {
        let path = rfd::FileDialog::new().set_title("Export character library").add_filter("JSON", &["json"]).set_file_name("characters.json").save_file()?;
        let json = serde_json::json!({ "characters": self.entries, "version": 1 });
        std::fs::write(&path, serde_json::to_string_pretty(&json).ok()?).ok()?;
        Some(path)
    }

    fn import_from(&mut self) -> Option<usize> {
        let path = rfd::FileDialog::new().set_title("Import character library").add_filter("JSON", &["json"]).pick_file()?;
        let text = std::fs::read_to_string(path).ok()?;
        let entries = parse(&text);
        let mut added = 0usize;
        for e in entries {
            let Some(name) = e.get("name").and_then(|v| v.as_str()).map(str::to_owned) else { continue; };
            if let Some(i) = self.position(&name) {
                // merge: keep existing, fill missing fields
                for (k, v) in e {
                    if k == "name" { continue; }
                    self.entries[i].entry(k).or_insert(v);
                }
            } else {
                self.entries.push(e);
                added += 1;
            }
        }
        if added > 0 || !self.entries.is_empty() { self.write(); }
        Some(added)
    }

    /// Atomic (temp file + rename): a crash never leaves half a library.
    fn write(&mut self) {
        let json = serde_json::json!({ "characters": self.entries });
        if let Some(dir) = self.file.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let tmp = self.file.with_extension("json.tmp");
        if std::fs::write(&tmp, serde_json::to_string_pretty(&json).unwrap_or_default()).is_ok() {
            let _ = std::fs::rename(tmp, &self.file);
        }
        self.modified = std::fs::metadata(&self.file).and_then(|m| m.modified()).ok();
    }
}

fn parse(text: &str) -> Vec<Entry> {
    let Ok(serde_json::Value::Object(mut root)) = serde_json::from_str(text) else { return Vec::new() };
    let Some(serde_json::Value::Array(list)) = root.remove("characters") else { return Vec::new() };
    list.into_iter()
        .filter_map(|v| match v {
            serde_json::Value::Object(e) if e.get("name").is_some_and(|n| n.is_string()) => Some(e),
            _ => None,
        })
        .collect()
}

/// File dialog for a character picture (PNG/WebP/SVG), starting in the Characters flow output.
fn pick_picture(start: &Path) -> Option<String> {
    let mut d = rfd::FileDialog::new().add_filter("Pictures", &["png", "webp", "svg"]);
    if start.is_dir() {
        d = d.set_directory(start);
    }
    d.pick_file().map(|p| p.display().to_string())
}

/// Folder dialog for a character's drawings, starting in the Characters flow output.
fn pick_folder(start: &Path) -> Option<String> {
    let mut d = rfd::FileDialog::new();
    if start.is_dir() {
        d = d.set_directory(start);
    }
    d.pick_folder().map(|p| p.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn library_keeps_voices_when_a_character_is_saved_again() {
        let dir = std::env::temp_dir().join(format!("local-llm-library-{}", std::process::id()));
        let file = dir.join("comedy").join("library").join("characters.json");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, r#"{"characters": [{"name": "Trump", "voice": "am_onyx", "pitch": -1}, "junk"]}"#).unwrap();
        let mut lib = Library::default();
        lib.refresh(&dir);
        assert_eq!(lib.names(), ["Trump"]);
        lib.keep("trump", "t.png", "boastful");
        lib.keep("Putin", "", "");
        let mut again = Library::default();
        again.refresh(&dir);
        assert_eq!(again.names(), ["trump", "Putin"]);
        assert_eq!(again.get("TRUMP"), Some(("t.png".into(), "boastful".into())));
        assert_eq!(again.entries[0]["voice"], "am_onyx");
        again.forget("putin");
        assert_eq!(again.names(), ["trump"]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn library_options_reach_the_command_line() {
        let c = Comedy { topic: "x".into(), save_cast: true, new_backgrounds: true, ..Default::default() };
        let a = c.args().unwrap();
        assert!(a.contains(&"--save-cast".to_string()) && a.contains(&"--new-backgrounds".to_string()));
    }
}

use std::collections::BTreeSet;
use std::time::Duration;

use eframe::egui::{self, RichText};

use super::{App, status_text};
use crate::flows::FlowId;
use crate::icons;
use crate::models::{Dl, Models, Share, Status, Task, ollama_id};
use crate::paths;
use crate::servers::{self, Server};
use crate::sys;
use crate::ui::{self, amber, green, red};

/// Which section of the Models page is shown.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(super) enum ModelsTab {
    #[default]
    Overview,
    Models,
    Storage,
    Processes,
}

impl ModelsTab {
    fn label(self) -> &'static str {
        match self {
            ModelsTab::Overview => "Overview",
            ModelsTab::Models => "Models",
            ModelsTab::Storage => "Storage",
            ModelsTab::Processes => "Processes",
        }
    }

    /// Stable key for the general settings file (the page reopens on the last tab).
    pub fn key(self) -> &'static str {
        match self {
            ModelsTab::Overview => "overview",
            ModelsTab::Models => "models",
            ModelsTab::Storage => "storage",
            ModelsTab::Processes => "processes",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key.trim().to_ascii_lowercase().as_str() {
            "models" => ModelsTab::Models,
            "storage" => ModelsTab::Storage,
            "processes" => ModelsTab::Processes,
            _ => ModelsTab::Overview,
        }
    }
}

/// A headline number in the overview: icon, big value, small label.
fn stat(ui: &mut egui::Ui, icon: icons::Icon, value: String, label: &str, color: egui::Color32) {
    egui::Frame::new()
        .fill(crate::theme::surface())
        .stroke(egui::Stroke::new(1.0, crate::theme::border()))
        .corner_radius(crate::theme::RADIUS)
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_min_width(170.0);
            ui.horizontal(|ui| {
                ui.add(icon.image(20.0, color));
                ui.vertical(|ui| {
                    ui.label(RichText::new(value).size(17.0).strong());
                    ui.label(RichText::new(label).small().color(crate::theme::muted()));
                });
            });
        });
}

impl App {
    pub(super) fn models_page(&mut self, ui: &mut egui::Ui) {
        let Some(models) = self.repo.as_ref().map(|r| r.models.clone()) else { return };
        ui::page_header(
            ui,
            icons::DATABASE,
            "Models",
            "Every model file in one place. Nothing is downloaded or stored twice: finished files are marked, files that already exist under another name - or as an Ollama model with the same bytes - are hard-linked instead of copied.",
        );
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Hardware benchmark reference:").small().weak());
            ui.hyperlink_to(RichText::new("llmdev.guide").small(), "https://llmdev.guide/");
        });
        ui.add_space(4.0);

        self.models_tabs(ui, &models);
        ui.add_space(6.0);
        let dir = self.models_dir();
        match self.models_tab {
            ModelsTab::Overview => self.models_overview(ui, &models, &dir),
            ModelsTab::Models => self.models_catalog(ui, &models),
            ModelsTab::Storage => self.models_storage(ui, &models, &dir),
            ModelsTab::Processes => self.model_process_manager(ui),
        }
    }

    /// Tab strip of the Models page: one section at a time instead of one long scroll.
    fn models_tabs(&mut self, ui: &mut egui::Ui, models: &Models) {
        let catalog = models.comfy.len() + models.ollama.len() + models.local.len();
        let entries = models.storage().entries.len();
        let tabs = [
            (ModelsTab::Overview, None),
            (ModelsTab::Models, Some(catalog)),
            (ModelsTab::Storage, Some(entries)),
            (ModelsTab::Processes, None),
        ];
        ui.horizontal_wrapped(|ui| {
            for (tab, count) in tabs {
                let selected = self.models_tab == tab;
                let color = if selected { ui::accent() } else { ui.visuals().text_color() };
                let text = match count {
                    Some(n) => format!("{}  {n}", tab.label()),
                    None => tab.label().to_string(),
                };
                let resp = ui.selectable_label(selected, RichText::new(text).color(color));
                if resp.clicked() {
                    self.models_tab = tab;
                    self.cfg.models_tab = tab.key().to_string();
                    self.save_config();
                }
                let t = ui.ctx().animate_bool(resp.id.with("models_tab"), selected);
                if t > 0.01 {
                    let y = resp.rect.bottom() - 2.0;
                    let w = resp.rect.width() * t;
                    ui.painter().line_segment(
                        [egui::pos2(resp.rect.left(), y), egui::pos2(resp.rect.left() + w, y)],
                        egui::Stroke::new(2.0, ui::accent()),
                    );
                }
            }
        });
    }

    fn models_overview(&mut self, ui: &mut egui::Ui, models: &Models, dir: &std::path::Path) {
        // The numbers first: what is installed, what the flows still need, what it costs.
        let catalog: Vec<String> = models
            .comfy
            .iter()
            .map(|m| m.id.clone())
            .chain(models.ollama.iter().map(|m| ollama_id(&m.model)))
            .chain(models.local.iter().map(|m| m.id.clone()))
            .collect();
        let installed = catalog.iter().filter(|id| models.status(id).usable()).count();
        let needed: Vec<String> = FlowId::ALL.iter().flat_map(|id| self.needs(*id).models).collect::<BTreeSet<_>>().into_iter().collect();
        let missing = needed.iter().filter(|m| !models.status(m).usable()).count();
        let st = models.storage();
        let free = st.free_bytes.or_else(|| sys::free_space(dir));
        let tiles = [
            (icons::CHECK_CIRCLE, format!("{installed} / {}", catalog.len()), "models installed", green()),
            (icons::ALERT, missing.to_string(), "missing for flows", if missing == 0 { green() } else { amber() }),
            (icons::DATABASE, sys::human(st.total_bytes), "used in models folder", ui::accent()),
            (icons::HARDDISK, free.map(sys::human).unwrap_or_else(|| "?".into()), "free on disk", ui::accent()),
        ];
        ui.horizontal_wrapped(|ui| {
            for (icon, value, label, color) in tiles {
                stat(ui, icon, value, label, color);
            }
        });
        ui.add_space(6.0);
        ui::card(ui, |ui| {
            ui.horizontal(|ui| {
                let c = ui.visuals().text_color();
                ui::icon(ui, icons::HARDDISK, c);
                ui.label(RichText::new("Models folder").strong());
                if ui.link(dir.display().to_string()).on_hover_text("open the folder").clicked() { sys::open(dir); }
                if let Some(free) = sys::free_space(dir) { ui.label(RichText::new(format!("{} free", sys::human(free))).weak()); }
            });
            ui.label(RichText::new("All model stores (ComfyUI/Ollama/HF/torch/rembg/Kokoro) live here. Downloads, cleanup, duplicates and storage moves are managed below.").small().weak());
        });
        ui.add_space(6.0);
        self.download_center(ui, models);
        ui.add_space(6.0);
        // everything the flows need with the current settings
        let needed: Vec<String> = FlowId::ALL.iter().flat_map(|id| self.needs(*id).models).collect::<BTreeSet<_>>().into_iter().collect();
        let missing: Vec<String> = needed.iter().filter(|m| !models.status(m).usable()).cloned().collect();
        let dup = models.duplicate_bytes();
        ui.horizontal(|ui| {
            let bytes = models.missing_bytes(&missing);
            if ui::button_enabled(
                ui,
                !missing.is_empty(),
                icons::DOWNLOAD,
                &format!("Download everything the flows need ({})", sys::human(bytes)),
            )
            .clicked()
            {
                for m in &missing {
                    models.enqueue(m, Task::Download);
                }
            }
            if dup > 0
                && ui::button(ui, icons::SHARE_VARIANT, &format!("Share duplicates with Ollama (frees {})", sys::human(dup))).clicked()
            {
                for c in models.comfy.iter() {
                    if matches!(models.share(&c.id), Some(Share::Duplicate { .. })) {
                        models.enqueue(&c.id, Task::Share);
                    }
                }
            }
            if ui::button(ui, icons::REFRESH, "Check again").clicked() {
                models.rescan();
            }
        });
        ui.add_space(4.0);
        ui.add_space(4.0);
        self.move_panel(ui, models);
    }

    /// The full catalog: filter, cleanup candidates and the grouped model list.
    fn models_catalog(&mut self, ui: &mut egui::Ui, models: &Models) {
        // Unused models cleanup
        let all_needed: std::collections::BTreeSet<String> = FlowId::ALL.iter().flat_map(|id| self.needs(*id).models).collect();
        let mut unused: Vec<(String, String, u64, bool)> = Vec::new();
        for m in models.comfy.iter() {
            let st = models.status(&m.id);
            if st.usable() && !all_needed.contains(&m.id) {
                let sz = match &st { Status::Present(p) | Status::SizeDiffers { path: p, .. } => std::fs::metadata(p).ok().map(|x| x.len()).unwrap_or(0), _ => 0 };
                unused.push((m.id.clone(), m.file.clone(), sz, true));
            }
        }
        for m in models.ollama.iter() {
            let id = ollama_id(&m.model);
            let st = models.status(&id);
            if st.usable() && !all_needed.contains(&id) {
                unused.push((id, m.model.clone(), m.size.unwrap_or(0), false));
            }
        }
        for m in models.local.iter() {
            let st = models.status(&m.id);
            if st.usable() && !all_needed.contains(&m.id) {
                let sz = match &st { Status::Present(p) | Status::SizeDiffers { path: p, .. } => std::fs::metadata(p).ok().map(|x| x.len()).unwrap_or(0), _ => 0 };
                unused.push((m.id.clone(), m.file.clone(), sz, true));
            }
        }
        if !unused.is_empty() {
            let total: u64 = unused.iter().map(|(_,_,s,_)| *s).sum();
            egui::CollapsingHeader::new(RichText::new(format!("Unused models cleanup ({} files, {})", unused.len(), sys::human(total))).color(amber()))
                .default_open(false)
                .show(ui, |ui| {
                    ui.label(RichText::new("Installed models not required by any current flow setting. Review before deleting - you may use them manually.").small().weak());
                    for (id, name, sz, _local) in &unused {
                        ui.horizontal(|ui| {
                            ui.label(name);
                            ui.label(RichText::new(sys::human(*sz)).small().weak());
                            if ui.small_button("Delete").clicked() {
                                self.confirm_delete_model = Some(id.clone());
                            }
                        });
                    }
                });
        }
        ui.add_space(4.0);
        let active = models.busy();
        ui.horizontal(|ui| {
            ui.label("Filter:");
            ui.add(egui::TextEdit::singleline(&mut self.models_filter).desired_width(220.0).hint_text("name, capability, used by..."));
            if !self.models_filter.is_empty() && ui::tool(ui, icons::CLOSE, "Clear filter").clicked() {
                self.models_filter.clear();
            }
        });
        let q = self.models_filter.trim().to_lowercase();
        let matches = |hay: &[&str]| q.is_empty() || hay.iter().any(|h| h.to_lowercase().contains(&q));
        ui.add_space(4.0);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            struct Row<'a> {
                id: String,
                name: String,
                detail: String,
                size: Option<u64>,
                params: &'a str,
                ram_gb: Option<f32>,
                vram_gb: Option<f32>,
                note: &'a str,
                capability: &'static str,
                source: &'static str,
            }
            fn capability(group: &str, used_by: &str, note: &str, name: &str) -> &'static str {
                let g = group.to_lowercase();
                let u = used_by.to_lowercase();
                let n = note.to_lowercase();
                let nm = name.to_lowercase();
                let hay = format!("{g} {u} {n} {nm}");
                if hay.contains("audio input") || hay.contains("speech-to-text") || hay.contains("asr") || hay.contains("transcri") || hay.contains("whisper") {
                    return "Audio input / ASR";
                }
                if hay.contains("tts") || hay.contains("text-to-speech") || hay.contains("voice") || hay.contains("kokoro") || hay.contains("breeze-tts") || hay.contains("audio8-tts") || hay.contains("voca") {
                    return "Text-to-speech";
                }
                if hay.contains("video") || hay.contains("wan") || hay.contains("img2video") || hay.contains("animate") {
                    return "Video generation";
                }
                if hay.contains("image") || hay.contains("flux") || hay.contains("sdxl") || hay.contains("qwen-image") || hay.contains("sticker") || hay.contains("caricature") || hay.contains("character") || hay.contains("vector") {
                    return "Image generation";
                }
                if hay.contains("vision") || hay.contains("multimodal") || hay.contains("vl") || hay.contains("caption") || hay.contains("clip rating") {
                    return "Vision / multimodal";
                }
                if hay.contains("coding") || hay.contains("llm") || hay.contains("text model") || hay.contains("qwen3") || hay.contains("ollama") || hay.contains("gguf") {
                    return "Text generation / coding";
                }
                "Other"
            }
            let mut rows: Vec<Row<'_>> = Vec::new();
            for m in models.comfy.iter() {
                let cap = capability(&m.group, &m.used_by, &m.note, &m.file);
                rows.push(Row {
                    id: m.id.clone(),
                    name: m.file.clone(),
                    detail: format!("ComfyUI · {}/{}", m.dir, m.file),
                    size: m.size,
                    params: &m.params,
                    ram_gb: m.ram_gb,
                    vram_gb: m.vram_gb,
                    note: &m.note,
                    capability: cap,
                    source: "ComfyUI",
                });
            }
            for m in models.ollama.iter() {
                let cap = capability(&m.group, &m.used_by, "", &m.model);
                rows.push(Row {
                    id: ollama_id(&m.model),
                    name: m.model.clone(),
                    detail: format!("Ollama · {}", m.group),
                    size: m.size,
                    params: &m.params,
                    ram_gb: m.ram_gb,
                    vram_gb: m.vram_gb,
                    note: "",
                    capability: cap,
                    source: "Ollama",
                });
            }
            for m in models.local.iter() {
                let cap = capability(&m.group, &m.used_by, &m.note, &m.file);
                rows.push(Row {
                    id: m.id.clone(),
                    name: m.file.clone(),
                    detail: format!("Local · {}/{}", m.dir, m.file),
                    size: m.size,
                    params: &m.params,
                    ram_gb: m.ram_gb,
                    vram_gb: m.vram_gb,
                    note: &m.note,
                    capability: cap,
                    source: "Local",
                });
            }
            let order = ["Audio input / ASR", "Text-to-speech", "Text generation / coding", "Vision / multimodal", "Image generation", "Video generation", "Other"];
            for cap in order {
                let mut cap_rows: Vec<&Row<'_>> = rows.iter().filter(|r| r.capability == cap).collect();
                cap_rows.sort_by_key(|r| r.size.unwrap_or(u64::MAX));
                let has = q.is_empty() || cap_rows.iter().any(|r| matches(&[&r.name, r.capability, &r.detail, r.note, r.params, r.source]));
                if !has { continue; }
                egui::CollapsingHeader::new(RichText::new(format!("{cap} ({})", cap_rows.len())).strong())
                    .default_open(cap != "Other" || !q.is_empty())
                    .show(ui, |ui| {
                        egui::Grid::new(("cap", cap)).num_columns(5).striped(true).spacing([12.0, 4.0]).min_col_width(70.0).show(ui, |ui| {
                            for r in cap_rows.into_iter().filter(|r| matches(&[&r.name, r.capability, &r.detail, r.note, r.params, r.source])) {
                                let tip = if r.note.is_empty() { format!("{}\nsource: {}", r.detail, r.source) } else { format!("{}\nsource: {}\n{}", r.detail, r.source, r.note) };
                                ui.label(&r.name).on_hover_text(tip);
                                let st = models.status(&r.id);
                                let disk = match &st { Status::Present(p) | Status::SizeDiffers { path: p, .. } => std::fs::metadata(p).ok().map(|m| m.len()), _ => None };
                                let size_text = match (disk, r.size) {
                                    (Some(d), Some(c)) => format!("{} on disk / {} dl", sys::human(d), if r.source=="Ollama" { format!("~{}", sys::human(c)) } else { sys::human(c) }),
                                    (Some(d), None) => format!("{} on disk", sys::human(d)),
                                    (None, Some(c)) => if r.source=="Ollama" { format!("~{} dl", sys::human(c)) } else { format!("{} dl", sys::human(c)) },
                                    (None, None) => "?".into(),
                                };
                                ui.label(size_text).on_hover_text("On-disk size / downloadable catalog size");
                                ui.label(model_resources(r.params, r.ram_gb, r.vram_gb)).on_hover_text("Parameters and estimated memory use");
                                if let Some(id) = row_status(ui, models, &r.id, r.note) {
                                    self.confirm_delete_model = Some(id);
                                }
                                ui.end_row();
                            }
                        });
                    });
            }
        });
        if active {
            ui.ctx().request_repaint_after(Duration::from_millis(250));
        }
    }

    fn models_storage(&mut self, ui: &mut egui::Ui, models: &Models, dir: &std::path::Path) {
        self.storage_overview(ui, models, dir);
        ui.add_space(6.0);
        self.workflow_storage_card(ui);
        ui.add_space(6.0);
        if !self.trash.is_empty() {
            ui::card(ui, |ui| {
                ui::card_title(ui, icons::DELETE_OUTLINE, "Trash / Undo", Some("recently deleted items (30 min window)"));
                let mut restore = None;
                let mut clear = false;
                for (i, t) in self.trash.iter().enumerate().rev().take(10) {
                    ui.horizontal(|ui| {
                        ui.label(&t.label);
                        ui.label(RichText::new(t.original.display().to_string()).small().weak());
                        if ui.small_button("Restore").clicked() { restore = Some(i); }
                    });
                }
                ui.horizontal(|ui| {
                    if ui.small_button("Clear trash list").clicked() { clear = true; }
                });
                if let Some(i) = restore {
                    match self.restore_trash(i) {
                        Ok(()) => { self.notify("Restored from trash".to_string(), false); models.rescan(); models.scan_storage(); }
                        Err(e) => self.notify(format!("Restore failed: {e}"), true),
                    }
                }
                if clear {
                    self.trash.clear();
                    if let Some(dir) = self.trash_dir() { let _ = super::trash_save(&dir, &self.trash); }
                }
            });
            ui.add_space(6.0);
        }
    }


    fn model_process_manager(&mut self, ui: &mut egui::Ui) {
        ui::card(ui, |ui| {
            ui::card_title(ui, icons::DESKTOP_TOWER, "Model process manager", Some("start/stop/unload model servers and routers"));
            let root = self.repo.as_ref().map(|r| r.paths.root.clone());
            ui.horizontal_wrapped(|ui| {
                let ollama_up = self.servers.up(crate::servers::Server::Ollama);
                let ollama_starting = crate::servers::starting(crate::servers::Server::Ollama);
                ui.label(RichText::new(format!("Ollama: {}", if ollama_up { "running" } else if ollama_starting { "starting" } else { "stopped" }))
                    .color(if ollama_up { green() } else if ollama_starting { amber() } else { ui.visuals().weak_text_color() }));
                if !ollama_up && !ollama_starting && ui.small_button("Start").clicked()
                    && let Some(root) = &root { let _ = crate::servers::start(crate::servers::Server::Ollama, root); }
                if ollama_up && ui.small_button("Stop").clicked() {
                    crate::servers::stop_ollama();
                    self.notify("Stopping Ollama...".to_string(), false);
                }
                if ui.small_button("Log").clicked() { crate::sys::open(&crate::servers::ollama_log()); }

                ui.separator();
                let comfy_up = self.servers.up(crate::servers::Server::Comfy);
                let comfy_starting = crate::servers::starting(crate::servers::Server::Comfy);
                ui.label(RichText::new(format!("ComfyUI: {}", if comfy_up { "running" } else if comfy_starting { "starting" } else { "stopped" }))
                    .color(if comfy_up { green() } else if comfy_starting { amber() } else { ui.visuals().weak_text_color() }));
                if !comfy_up && !comfy_starting && ui.small_button("Start").clicked()
                    && let Some(root) = &root { let _ = crate::servers::start(crate::servers::Server::Comfy, root); }
            });

            ui.add_space(6.0);
            let (url, model, _exe) = self.llama_config();
            let llama = self.coding.lock().unwrap().llama.status.clone();
            let busy = self.coding.lock().unwrap().llama.busy;
            ui.horizontal_wrapped(|ui| {
                let (label, color) = match &llama {
                    Some(Ok(r)) if r.loaded(&model) => (format!("llama.cpp: {} loaded", crate::llamacpp::display_name(&model)), green()),
                    Some(Ok(r)) if r.loaded_names().is_empty() => ("llama.cpp: router up, no model loaded".to_string(), amber()),
                    Some(Ok(r)) => (format!("llama.cpp: {} model(s) loaded", r.loaded_names().len()), green()),
                    Some(Err(_)) => ("llama.cpp: router not answering".to_string(), ui.visuals().weak_text_color()),
                    None => ("llama.cpp: status unknown".to_string(), ui.visuals().weak_text_color()),
                };
                ui.label(RichText::new(label).color(color));
                if let Some(b) = busy { ui.label(RichText::new(format!("({b})")).small().weak()); }
            });
            ui.horizontal_wrapped(|ui| {
                if ui.small_button("Refresh status").clicked() { self.poll_llama_router(); }
                if ui.add_enabled(busy.is_none(), egui::Button::new("Start router")).clicked() {
                    let ctx = self.llama_ctx();
                    let presets = self.repo.as_ref().map(|r| r.paths.root.join("config/llama-models.ini"));
                    let console = self.console.clone();
                    self.llama_job("starting router", move |url, model, exe| {
                        crate::llamacpp::start(&url, &exe, ctx, presets.as_deref(), &console)?;
                        crate::llamacpp::wait_until_up(&url, std::time::Duration::from_secs(30))?;
                        crate::llamacpp::ensure_loaded(&url, &model, std::time::Duration::from_secs(300))?;
                        Ok(format!("router ready with {}", crate::llamacpp::display_name(&model)))
                    });
                }
                if ui.add_enabled(busy.is_none(), egui::Button::new("Load model")).clicked() {
                    self.llama_job("loading model", |url, model, _| {
                        crate::llamacpp::ensure_loaded(&url, &model, std::time::Duration::from_secs(300))?;
                        Ok(format!("loaded {}", crate::llamacpp::display_name(&model)))
                    });
                }
                if ui.add_enabled(busy.is_none(), egui::Button::new("Unload all")).clicked() {
                    self.llama_job("unloading llama models", |url, _, _| crate::llamacpp::unload_all(&url));
                }
                if ui.add_enabled(busy.is_none(), egui::Button::new("Stop router")).clicked() {
                    self.llama_job("stopping router", |url, _, _| crate::llamacpp::stop(&url));
                }
            });
            ui.label(RichText::new(format!("Router: {url}  •  Model: {}", crate::llamacpp::display_name(&model))).small().weak());
        });
    }

    fn download_center(&mut self, ui: &mut egui::Ui, models: &Models) {
        ui::card(ui, |ui| {
            ui::card_title(ui, icons::DOWNLOAD, "Downloads", Some("get only what you need"));
            let needed: Vec<String> = FlowId::ALL.iter().flat_map(|id| self.needs(*id).models).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
            let missing: Vec<String> = needed.iter().filter(|m| !models.status(m).usable()).cloned().collect();
            let bytes = models.missing_bytes(&missing);
            ui.horizontal_wrapped(|ui| {
                if ui::button_enabled(ui, !missing.is_empty(), icons::DOWNLOAD, &format!("Download all required ({}, {} files)", sys::human(bytes), missing.len())).clicked() {
                    for m in &missing { models.enqueue(m, Task::Download); }
                }
                if ui::button(ui, icons::REFRESH, "Rescan").clicked() { models.rescan(); models.scan_storage(); }
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.label("Selected workflow:");
                let pick_title = self.cfg.forms.get(self.models_flow_pick).title().to_owned();
                egui::ComboBox::from_id_salt("models-flow-pick-top").selected_text(&pick_title).show_ui(ui, |ui| {
                    for id in FlowId::ALL { ui.selectable_value(&mut self.models_flow_pick, id, self.cfg.forms.get(id).title()); }
                });
                let flow_needed: Vec<String> = self.needs(self.models_flow_pick).models.into_iter().collect();
                let flow_missing: Vec<String> = flow_needed.iter().filter(|m| !models.status(m).usable()).cloned().collect();
                let fbytes = models.missing_bytes(&flow_missing);
                if ui::button_enabled(ui, !flow_missing.is_empty(), icons::DOWNLOAD, &format!("Download selected ({})", sys::human(fbytes))).clicked() {
                    for m in &flow_missing { models.enqueue(m, Task::Download); }
                }
                if flow_missing.is_empty() && !flow_needed.is_empty() { ui.label(RichText::new("Ready").small().color(green())); }
                else if !flow_missing.is_empty() { ui.label(RichText::new(format!("{} missing", flow_missing.len())).small().color(amber())); }
            });
        });
    }

    fn workflow_storage_card(&mut self, ui: &mut egui::Ui) {
        let Some(root) = self.repo.as_ref().map(|r| r.paths.root.clone()) else { return; };
        ui::card(ui, |ui| {
            ui::card_title(ui, icons::FOLDER_OPEN, "Workflow storage / cleanup", Some("outputs, caches, downloads"));
            let mut rows: Vec<(String, std::path::PathBuf, u64)> = Vec::new();
            for name in ["workflows","ComfyUI_windows_portable/output","ComfyUI_windows_portable/input","ComfyUI_windows_portable/temp"] {
                let p = root.join(name);
                if p.exists() { rows.push((name.to_string(), p.clone(), crate::models::store::dir_size(&p))); }
            }
            // common generated output dirs
            let wf = root.join("workflows");
            if wf.is_dir()
                && let Ok(entries) = std::fs::read_dir(&wf) {
                    for e in entries.flatten() {
                        let p = e.path();
                        if !p.is_dir() { continue; }
                        for sub in ["out","downloads","cache","emoji_cache"] {
                            let sp = p.join(sub);
                            if sp.exists() { rows.push((format!("workflows/{}/{}", e.file_name().to_string_lossy(), sub), sp.clone(), crate::models::store::dir_size(&sp))); }
                        }
                    }
                }
            rows.sort_by_key(|a| std::cmp::Reverse(a.2));
            let total: u64 = rows.iter().map(|(_,_,s)| *s).sum();
            ui.label(RichText::new(format!("Found {} locations, total {}", rows.len(), sys::human(total))).small().weak());
            egui::Grid::new("workflow_storage_grid").num_columns(4).striped(true).spacing([10.0,4.0]).show(ui, |ui| {
                ui.label(RichText::new("Location").strong()); ui.label(RichText::new("Size").strong()); ui.label(RichText::new("Action").strong()); ui.label(""); ui.end_row();
                for (name, path, size) in rows.into_iter().take(30) {
                    ui.label(name);
                    ui.label(sys::human(size));
                    if ui.small_button("Open").clicked() { sys::open(&path); }
                    if ui.small_button("Trash").clicked() {
                        let label = path.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_else(|| "item".into());
                        match self.move_to_trash(&path, label) {
                            Ok(_) => { self.notify(format!("Moved {} to trash", path.display()), false); }
                            Err(e) => { self.notify(format!("Trash failed: {e}"), true); }
                        }
                    }
                    ui.end_row();
                }
            });
            ui.label(RichText::new("Trash uses the same restore window as model deletes. Move only generated outputs/caches you don't need.").small().weak());
        });
    }

    fn storage_overview(&mut self, ui: &mut egui::Ui, models: &Models, dir: &std::path::Path) {
        let st = models.storage();
        ui::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add(icons::DATABASE.image(18.0, ui::accent()));
                ui.label(RichText::new("Storage overview").strong());
                if st.scanning {
                    ui.spinner();
                    ui.label(RichText::new("scanning...").small().weak());
                }
                if ui::button(ui, icons::REFRESH, "Scan storage").clicked() {
                    models.scan_storage();
                }
            });
            let free = st.free_bytes.or_else(|| sys::free_space(dir));
            let used = st.total_bytes;
            if let Some(free) = free {
                let total_disk = used.saturating_add(free);
                if total_disk > 0 {
                    let frac = used as f32 / total_disk as f32;
                    let text = format!("{} used in models folder · {} free on disk", sys::human(used), sys::human(free));
                    ui::progress(ui, Some(frac), ui.available_width().min(520.0), &text, ui::level_color(frac));
                }
            } else {
                ui.label(RichText::new(format!("{} used in models folder", sys::human(used))).weak());
            }

            if !st.entries.is_empty() {
                ui.add_space(4.0);
                egui::Grid::new("storage_overview_grid").num_columns(4).striped(true).spacing([12.0, 4.0]).show(ui, |ui| {
                    ui.label(RichText::new("Location").strong());
                    ui.label(RichText::new("Size").strong());
                    ui.label(RichText::new("Path").strong());
                    ui.label(RichText::new("").strong());
                    ui.end_row();
                    for e in &st.entries {
                        let name = e.label.clone();
                        ui.label(&name);
                        ui.label(sys::human(e.bytes));
                        let path_str = e.path.display().to_string();
                        if ui.link(RichText::new(&path_str).small()).on_hover_text("open in Explorer").clicked() {
                            if e.path.is_dir() { sys::open(&e.path); } else { crate::jobs::open_dir(&e.path); }
                        }
                        ui.horizontal(|ui| {
                            if e.managed {
                                let tip = if e.path.is_dir() { "delete this folder and its contents" } else { "delete this file" };
                                if ui::tool(ui, icons::DELETE_OUTLINE, tip).clicked() {
                                    self.confirm_delete_storage = Some(e.path.clone());
                                }
                            } else {
                                ui.label(RichText::new("old store").small().weak());
                            }
                        });
                        ui.end_row();
                    }
                });
            } else if !st.scanning {
                ui.label(RichText::new("No storage data yet - click Scan storage.").small().weak());
            }

            // Duplicate finder: same-size heuristic + content hash scan
            let mut by_size: std::collections::BTreeMap<u64, Vec<&crate::models::StorageEntry>> = std::collections::BTreeMap::new();
            for e in &st.entries {
                if e.bytes >= 1024 * 1024 { by_size.entry(e.bytes).or_default().push(e); }
            }
            let dups: Vec<_> = by_size.into_iter().filter(|(_, v)| v.len() > 1).collect();
            let hash_scan = models.hash_scan_state();
            let hash_dups = models.hash_duplicates();
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Duplicates").small().strong());
                if hash_scan.scanning {
                    if ui.small_button("Cancel hash scan").clicked() { models.cancel_hash_duplicate_scan(); }
                } else if ui.small_button("Scan by content hash").clicked() {
                    models.start_hash_duplicate_scan();
                }
            });
            if hash_scan.scanning || hash_scan.total > 0 || !hash_scan.message.is_empty() {
                ui.label(RichText::new(format!("Content-hash scan: {} ({}/{})", hash_scan.message, hash_scan.scanned, hash_scan.total)).small().weak());
                if hash_scan.bytes_total > 0 {
                    ui.add(egui::ProgressBar::new((hash_scan.bytes_done as f32 / hash_scan.bytes_total.max(1) as f32).clamp(0.0,1.0)).show_percentage());
                }
            }
            if !hash_dups.is_empty() {
                egui::CollapsingHeader::new(RichText::new(format!("Content-hash duplicates: {} groups", hash_dups.len())).small().color(amber()))
                    .default_open(true)
                    .show(ui, |ui| {
                        ui.label(RichText::new("Exact byte-identical files (sha256). Verify before deleting.").small().weak());
                        for g in hash_dups.iter().take(20) {
                            ui.label(RichText::new(format!("{} - {} files - {}", sys::human(g.size), g.paths.len(), &g.sha256[..12.min(g.sha256.len())])).small().strong());
                            for p in &g.paths {
                                let managed = st.entries.iter().any(|e| e.path == *p && e.managed);
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(p.display().to_string()).small());
                                    if managed && ui.small_button("Delete").clicked() {
                                        self.confirm_delete_storage = Some(p.clone());
                                    }
                                });
                            }
                        }
                    });
            }
            if !dups.is_empty() {
                egui::CollapsingHeader::new(RichText::new(format!("Possible duplicates (same size): {} groups", dups.len())).small().color(amber()))
                    .default_open(false)
                    .show(ui, |ui| {
                        ui.label(RichText::new("Heuristic: entries with identical size. Verify before deleting.").small().weak());
                        for (sz, group) in dups.iter().take(20) {
                            ui.label(RichText::new(format!("{} - {} entries", sys::human(*sz), group.len())).small().strong());
                            for e in group {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(e.path.display().to_string()).small());
                                    if e.managed && ui.small_button("Delete").clicked() {
                                        self.confirm_delete_storage = Some(e.path.clone());
                                    }
                                });
                            }
                        }
                    });
            }
        });
    }

    /// Offers to move files into the configured folders, and shows the move while it runs.
    fn move_panel(&mut self, ui: &mut egui::Ui, models: &Models) {
        if let Some(mv) = models.moving() {
            ui::card(ui, |ui| {
                if mv.finished {
                    let (icon, color, text) = if mv.errors.is_empty() {
                        (icons::CHECK_CIRCLE, green(), "Models moved.".to_owned())
                    } else {
                        (icons::ALERT, amber(), format!("Moved, {} file(s) could not be moved:", mv.errors.len()))
                    };
                    ui::status(ui, icon, color, text);
                    for e in &mv.errors {
                        ui.label(RichText::new(e).small().color(red()));
                    }
                    if ui::button(ui, icons::CLOSE, "OK").clicked() {
                        models.clear_move();
                        if mv.errors.is_empty() {
                            self.cfg.ollama_prev = None;
                            self.cfg.models_prev = None;
                            self.configure_models();
                        }
                    }
                } else {
                    let frac = mv.done as f32 / mv.total.max(1) as f32;
                    let text = format!("moving {} · {} / {}", mv.file, sys::human(mv.done), sys::human(mv.total));
                    ui::progress(ui, Some(frac), ui.available_width(), &text, ui::accent());
                    ui.ctx().request_repaint_after(Duration::from_millis(250));
                }
            });
            return;
        }
        let plan = models.move_plan();
        if plan.is_empty() {
            return;
        }
        let bytes: u64 = plan.iter().map(|m| m.size).sum();
        let mut labels: Vec<(&str, u64)> = Vec::new();
        for m in &plan {
            match labels.iter_mut().find(|(l, _)| *l == m.label) {
                Some((_, b)) => *b += m.size,
                None => labels.push((m.label, m.size)),
            }
        }
        let ollama_dir = self.models_dir().join(paths::OLLAMA);
        let moves_ollama = plan.iter().any(|m| m.to.starts_with(&ollama_dir));
        ui::card(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui::icon(ui, icons::FOLDER_MOVE, amber());
                let from: Vec<String> = labels.iter().map(|(l, b)| format!("{l} {}", sys::human(*b))).collect();
                ui.label(format!(
                    "{} file(s) ({}) are still outside the models folder: {}.",
                    plan.len(),
                    sys::human(bytes),
                    from.join(", ")
                ))
                .on_hover_text("Hugging Face and torch: only their model caches move (other programs download again if they need them)");
                let running = (moves_ollama && self.servers.up(Server::Ollama)) || self.servers.up(Server::Comfy);
                if running {
                    ui.label(RichText::new("Stop ComfyUI and Ollama first:").color(amber()));
                    if self.servers.up(Server::Ollama) && ui::button(ui, icons::POWER, "Stop Ollama").clicked() {
                        servers::stop_ollama();
                    }
                }
                if ui.button("Dry run").on_hover_text("Show what would be moved (no files changed)").clicked() {
                    let preview = plan.iter().take(10).map(|m| format!("{} -> {}", m.from.display(), m.to.display())).collect::<Vec<_>>().join("
");
                    self.notify(format!("Dry run: {} files, {}
{}", plan.len(), sys::human(bytes), preview), false);
                }
                if ui::button_enabled(ui, !running, icons::FOLDER_MOVE, "Move them")
                    .on_hover_text("instant on the same drive, otherwise copied and then deleted")
                    .clicked()
                {
                    models.start_move(plan);
                }
            });
        });
    }
}

fn model_resources(params: &str, ram_gb: Option<f32>, vram_gb: Option<f32>) -> String {
    let mut parts: Vec<String> = Vec::new();
    if !params.is_empty() {
        parts.push(format!("{params} params"));
    }
    if let Some(v) = vram_gb {
        parts.push(format!("{} VRAM", fmt_gb(v)));
    }
    if let Some(r) = ram_gb {
        parts.push(format!("{} RAM", fmt_gb(r)));
    }
    if parts.is_empty() { "—".to_owned() } else { parts.join(" · ") }
}

fn fmt_gb(gb: f32) -> String {
    if gb >= 10.0 || (gb - gb.round()).abs() < 0.05 {
        format!("{:.0} GB", gb)
    } else {
        format!("{:.1} GB", gb)
    }
}

fn row_status(ui: &mut egui::Ui, models: &Models, id: &str, note: &str) -> Option<String> {
    let mut delete = None;
    match models.download(id) {
        Some(Dl::Queued) => {
            ui::status(ui, icons::TIMER_SAND, egui::Color32::GRAY, "waiting");
            if ui::tool(ui, icons::CLOSE, "cancel").clicked() {
                models.cancel(id);
            }
        }
        Some(Dl::Running { done, total, rate, verb }) => {
            let text = match total {
                Some(t) if rate > 0.0 => {
                    let eta = (t.saturating_sub(done) as f64 / rate) as u64;
                    format!(
                        "{verb} {} / {} · {}/s · {}:{:02} left",
                        sys::human(done),
                        sys::human(t),
                        sys::human(rate as u64),
                        eta / 60,
                        eta % 60
                    )
                }
                Some(t) => format!("{verb} {} / {}", sys::human(done), sys::human(t)),
                None => format!("{verb} {}", sys::human(done)),
            };
            let frac = total.map(|t| done as f32 / t.max(1) as f32);
            ui::progress(ui, frac, 320.0, &text, ui::accent());
            if ui::tool(ui, icons::CLOSE, "cancel (resumes later)").clicked() {
                models.cancel(id);
            }
        }
        Some(Dl::Failed(e)) => {
            ui::status(ui, icons::ALERT_CIRCLE, red(), "failed").on_hover_text(e.as_str());
            ui.horizontal(|ui| {
                if ui::button(ui, icons::REFRESH, "Retry").clicked() {
                    models.dismiss(id);
                    models.enqueue(id, Task::Download);
                }
                if ui::tool(ui, icons::CLOSE, "dismiss").clicked() {
                    models.dismiss(id);
                }
                ui.label(RichText::new(e).small().color(red()));
            });
        }
        None => {
            let status = models.status(id);
            let (icon, text, color) = status_text(&status);
            ui.horizontal(|ui| {
                ui::status(ui, icon, color, text);
                match models.share(id) {
                    Some(Share::Shared(with)) => {
                        ui::icon(ui, icons::LINK, green()).on_hover_text(format!("one copy on disk, shared with {with}"));
                    }
                    Some(Share::Duplicate { with, .. }) => {
                        ui::icon(ui, icons::CONTENT_COPY, amber())
                            .on_hover_text(format!("the same bytes are stored a second time by {with}"));
                    }
                    None => {}
                }
            });
            ui.horizontal(|ui| match &status {
                Status::Present(p) | Status::SizeDiffers { path: p, .. } => {
                    if ui::tool(ui, icons::FOLDER_OPEN, "show in Explorer").clicked() {
                        crate::jobs::open_dir(p);
                    }
                    if matches!(models.share(id), Some(Share::Duplicate { .. }))
                        && ui::button(ui, icons::SHARE_VARIANT, "Share")
                            .on_hover_text("verify the bytes, then keep one copy for both tools")
                            .clicked()
                    {
                        models.enqueue(id, Task::Share);
                    }
                    let has_sha = models.comfy_model(id).is_some_and(|m| m.sha256.is_some())
                        || models.local_model(id).is_some_and(|m| m.sha256.is_some());
                    if has_sha
                        && ui::button(ui, icons::CHECK_CIRCLE, "Verify")
                            .on_hover_text("verify file integrity against sha256 from models.json")
                            .clicked()
                    {
                        models.enqueue(id, Task::Verify);
                    }
                    if let Status::SizeDiffers { .. } = status {
                        if ui::button(ui, icons::DOWNLOAD, "Resume").on_hover_text("continue it as an unfinished download").clicked() {
                            models.enqueue(id, Task::Download);
                        }
                        if ui::button(ui, icons::SWAP_HORIZONTAL, "Replace").on_hover_text("download the listed file over it").clicked() {
                            models.enqueue(id, Task::Replace);
                        }
                    }
                    if ui::tool(ui, icons::DELETE_OUTLINE, "delete from disk").clicked() {
                        delete = Some(id.to_owned());
                    }
                }
                Status::Linkable(_) => {
                    if ui::button(ui, icons::LINK_VARIANT, "Link").clicked() {
                        models.enqueue(id, Task::Download);
                    }
                }
                Status::Missing { partial } => {
                    if ui::button(ui, icons::DOWNLOAD, if *partial > 0 { "Resume" } else { "Download" }).clicked() {
                        models.enqueue(id, Task::Download);
                    }
                    if *partial > 0 && ui::tool(ui, icons::DELETE_OUTLINE, "delete partial download").clicked() {
                        delete = Some(id.to_owned());
                    }
                }
                Status::Manual => {
                    ui.label(RichText::new(note).small().color(amber()));
                }
                Status::Unknown => {}
            });
        }
    }
    delete
}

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

        let dir = self.models_dir();
        ui::card(ui, |ui| {
            ui.horizontal(|ui| {
                let c = ui.visuals().text_color();
                ui::icon(ui, icons::HARDDISK, c);
                ui.label("Models folder:");
                if ui.link(dir.display().to_string()).on_hover_text("open the folder").clicked() {
                    sys::open(&dir);
                }
                if let Some(free) = sys::free_space(&dir) {
                    ui.label(RichText::new(format!("{} free", sys::human(free))).weak());
                }
            });
            ui.label(
                RichText::new("ComfyUI, Ollama, Hugging Face, torch, rembg and Kokoro all store their models here. Change it under Settings > Model storage.")
                    .small()
                    .weak(),
            );
        });
        ui.add_space(6.0);
        self.storage_overview(ui, &models, &dir);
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
        self.move_panel(ui, &models);
        ui.add_space(6.0);

        let active = models.busy();
        ui.horizontal(|ui| {
            ui.label("Filter:");
            ui.add(egui::TextEdit::singleline(&mut self.models_filter).desired_width(220.0).hint_text("name, group, used by..."));
            if !self.models_filter.is_empty() && ui::tool(ui, icons::CLOSE, "Clear filter").clicked() {
                self.models_filter.clear();
            }
        });
        let q = self.models_filter.trim().to_lowercase();
        let matches = |hay: &[&str]| q.is_empty() || hay.iter().any(|h| h.to_lowercase().contains(&q));
        ui.add_space(4.0);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let mut groups: Vec<&str> = Vec::new();
            for m in models.comfy.iter() {
                if !groups.contains(&m.group.as_str()) {
                    groups.push(&m.group);
                }
            }
            for group in groups {
                let group_has = q.is_empty() || models.comfy.iter().any(|m| m.group == group && matches(&[&m.file, &m.dir, &m.group, &m.used_by, &m.note, &m.params]));
                if !group_has { continue; }
                egui::CollapsingHeader::new(RichText::new(format!("ComfyUI · {group}")).strong())
                    .default_open(!group.starts_with("Extra") || !q.is_empty())
                    .show(ui, |ui| {
                        egui::Grid::new(("g", group)).num_columns(5).striped(true).spacing([12.0, 4.0]).min_col_width(70.0).show(
                            ui,
                            |ui| {
                                for m in models.comfy.iter().filter(|m| m.group == group && matches(&[&m.file, &m.dir, &m.group, &m.used_by, &m.note, &m.params])) {
                                    ui.label(&m.file).on_hover_text(format!(
                                        "{}/{}\nused by: {}{}",
                                        m.dir,
                                        m.file,
                                        m.used_by,
                                        if m.note.is_empty() { String::new() } else { format!("\n{}", m.note) }
                                    ));
                                    ui.label(m.size.map(sys::human).unwrap_or_else(|| "?".into()));
                                    ui.label(model_resources(&m.params, m.ram_gb, m.vram_gb))
                                        .on_hover_text("Parameters and estimated memory use");
                                    if let Some(id) = row_status(ui, &models, &m.id, &m.note) {
                                        self.confirm_delete_model = Some(id);
                                    }
                                    ui.end_row();
                                }
                            },
                        );
                    });
            }
            let mut ollama_groups: Vec<&str> = Vec::new();
            for m in models.ollama.iter() {
                if !ollama_groups.contains(&m.group.as_str()) {
                    ollama_groups.push(&m.group);
                }
            }
            for group in ollama_groups {
                let group_has = q.is_empty() || models.ollama.iter().any(|m| m.group == group && matches(&[&m.model, &m.group, &m.used_by, &m.params]));
                if !group_has { continue; }
                egui::CollapsingHeader::new(RichText::new(format!("Ollama · {group}")).strong())
                    .default_open(!group.starts_with("Coding") || !q.is_empty())
                    .show(ui, |ui| {
                        egui::Grid::new(("o", group)).num_columns(5).striped(true).spacing([12.0, 4.0]).min_col_width(70.0).show(
                            ui,
                            |ui| {
                                for m in models.ollama.iter().filter(|m| m.group == group && matches(&[&m.model, &m.group, &m.used_by, &m.params])) {
                                    ui.label(&m.model).on_hover_text(format!("used by: {}", m.used_by));
                                    ui.label(m.size.map(|s| format!("~{}", sys::human(s))).unwrap_or_else(|| "?".into()));
                                    ui.label(model_resources(&m.params, m.ram_gb, m.vram_gb))
                                        .on_hover_text("Parameters and estimated memory use");
                                    if let Some(id) = row_status(ui, &models, &ollama_id(&m.model), "") {
                                        self.confirm_delete_model = Some(id);
                                    }
                                    ui.end_row();
                                }
                            },
                        );
                    });
            }
            let mut local_groups: Vec<&str> = Vec::new();
            for m in models.local.iter() {
                if !local_groups.contains(&m.group.as_str()) {
                    local_groups.push(&m.group);
                }
            }
            for group in local_groups {
                let group_has = q.is_empty() || models.local.iter().any(|m| m.group == group && matches(&[&m.file, &m.dir, &m.group, &m.used_by, &m.note, &m.params]));
                if !group_has { continue; }
                egui::CollapsingHeader::new(RichText::new(group).strong()).default_open(true).show(ui, |ui| {
                    egui::Grid::new(("l", group)).num_columns(5).striped(true).spacing([12.0, 4.0]).min_col_width(70.0).show(ui, |ui| {
                        for m in models.local.iter().filter(|m| m.group == group && matches(&[&m.file, &m.dir, &m.group, &m.used_by, &m.note, &m.params])) {
                            ui.label(&m.file).on_hover_text(format!(
                                "{}/{}\nused by: {}{}",
                                m.dir,
                                m.file,
                                m.used_by,
                                if m.note.is_empty() { String::new() } else { format!("\n{}", m.note) }
                            ));
                            ui.label(m.size.map(sys::human).unwrap_or_else(|| "?".into()));
                            ui.label(model_resources(&m.params, m.ram_gb, m.vram_gb))
                                .on_hover_text("Parameters and estimated memory use");
                            if let Some(id) = row_status(ui, &models, &m.id, &m.note) {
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
                        let name = if e.managed { e.label.clone() } else { e.label.clone() };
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

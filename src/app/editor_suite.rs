use std::time::Instant;

use eframe::egui;
use egui::RichText;

use super::tutorial::Area;
use super::App;
use crate::flows::FlowId;
use crate::icons;
use crate::theme::{accent, amber, green, muted, red, text};
use crate::ui;

/// Height of the text lane under the clip strip.
const TEXT_LANE_H: f32 = 20.0;

/// The three editing modes the studio offers, in the order they are shown.
const MODES: [(&str, &str); 3] = [
    ("approval", "Edit approval"),
    ("auto", "Fully automatic"),
    ("assisted", "Assisted AI + manual"),
];

fn mode_name(mode: &str) -> &'static str {
    match mode {
        "auto" => "Fully automatic",
        "assisted" => "Assisted AI + manual",
        _ => "Edit approval",
    }
}

fn mode_hint(mode: &str) -> &'static str {
    match mode {
        "auto" => "AI cuts, captions and exports the sequence end to end",
        "assisted" => "AI suggests, every manual tool stays available",
        _ => "AI proposes each cut, you approve it before it is applied",
    }
}

impl App {
    fn active_workspace(&self) -> Option<crate::config::WorkspaceSettings> {
        self.ws_settings.clone().or_else(|| self.workspace_settings())
    }

    /// True while a timeline render is still running.
    fn editor_rendering(&self) -> bool {
        self.jobs.get(&FlowId::Editor).is_some_and(|h| h.job.lock().unwrap().running())
    }

    /// Renders the timeline's real media files into the workspace's exports folder by queueing a
    /// `local-llm-tools merge` run as the Video Editor flow's job.
    fn render_timeline(&mut self) {
        let Some(root) = self.repo.as_ref().map(|r| r.paths.root.clone()) else { return };
        if !crate::paths::tools_bin(&root).is_file() {
            return self.notify("Build local-llm-tools first: cargo build -p local-llm-tools".to_string(), true);
        }
        let clips: Vec<std::path::PathBuf> = self.editor_timeline.iter().filter_map(|c| c.path.clone()).collect();
        if clips.is_empty() {
            return self.notify("Add media from the bin to the timeline first".to_string(), true);
        }
        let exports = self
            .active_workspace()
            .map(|w| std::path::PathBuf::from(w.exports_dir))
            .unwrap_or_else(|| root.join("editor").join("out"));
        let _ = std::fs::create_dir_all(&exports);
        let mut n = 1;
        while exports.join(format!("timeline-{n}.mp4")).exists() { n += 1; }
        let out = exports.join(format!("timeline-{n}.mp4"));
        let crossfade = self.editor_transitions.first().map(|t| t.seconds).unwrap_or(0.0);
        let args = crate::app::timeline_export_args(&clips, &out, crossfade);
        let launch = crate::jobs::Launch {
            title: "Editor export".into(),
            root: root.clone(),
            python: crate::paths::Paths { root: root.clone() }.python(),
            script: std::path::PathBuf::new(),
            tool: Some("merge".into()),
            args,
            servers: Vec::new(),
            console: false,
            out_dir: exports.clone(),
            meta: serde_json::json!({ "flow": "editor", "clips": clips.len() }),
        };
        if self.running.is_none() {
            self.start(FlowId::Editor, launch);
        } else {
            self.queue.push_back((FlowId::Editor, launch));
        }
        self.notify(format!("Rendering {} clip(s) to {}", clips.len(), out.display()), false);
    }

    /// Split the selected clip at the playhead, shared by the Split button and the S key.
    fn split_selected_at_playhead(&mut self, total: f32) {
        let Some(i) = self.editor_selected_clip else { return };
        let Some(c) = self.editor_timeline.get(i).cloned() else { return };
        // Where the playhead is inside the clip, on the overlapped timeline.
        let (spans, _) = crate::app::timeline_spans(&self.editor_timeline, &self.editor_transitions);
        let (start, len) = spans.get(i).copied().unwrap_or((0.0, c.seconds.max(0.5)));
        let local = (self.editor_playhead * total - start) / len.max(0.001);
        if let Some((a, b)) = crate::app::split_clip_seconds(c.seconds, local) {
            self.editor_timeline[i].seconds = a;
            self.editor_timeline.insert(i + 1, crate::app::EditorClip {
                name: format!("{}b", c.name),
                seconds: b,
                speed: c.speed,
                muted: c.muted,
                solo: c.solo,
                path: c.path.clone(),
            });
            self.editor_selected_clip = Some(i + 1);
            self.editor_select_pulse = 1.0;
            // The fade that was after the whole clip now follows its second half.
            for t in &mut self.editor_transitions {
                if t.after >= i {
                    t.after += 1;
                }
            }
            self.editor_crossfade_drag = None;
        }
    }

    /// Keeps the fades lined up after clip `i` leaves the timeline.
    fn forget_clip_fades(&mut self, i: usize) {
        self.editor_transitions.retain(|t| t.after != i);
        for t in &mut self.editor_transitions {
            if t.after > i {
                t.after -= 1;
            }
        }
        self.editor_crossfade_drag = None;
    }

    /// Start or pause playback, restarting from the loop in (or the start) at the end.
    fn toggle_playback(&mut self) {
        self.editor_playing = !self.editor_playing;
        if self.editor_playing && self.editor_playhead_target >= 0.999 {
            self.editor_playhead_target = if self.editor_loop_enabled { self.editor_loop_in } else { 0.0 };
            self.editor_playhead = self.editor_playhead_target;
        }
    }

    pub(super) fn editor_suite_screen(&mut self, ui: &mut egui::Ui) {
        // A fade can outlive its clips (removed, reordered, trimmed): drop the stale ones and
        // keep every length within half of its neighbours.
        crate::app::prune_transitions(&mut self.editor_transitions, self.editor_timeline.len());
        for t in &mut self.editor_transitions {
            t.seconds = t.seconds.min(crate::app::crossfade_max(&self.editor_timeline, t.after));
        }
        // The timeline survives restarts: write it back when it changed.
        if self.editor_timeline != self.cfg.editor_timeline {
            self.cfg.editor_timeline = self.editor_timeline.clone();
            self.save_config();
        }
        if self.editor_transitions != self.cfg.editor_transitions {
            self.cfg.editor_transitions = self.editor_transitions.clone();
            self.save_config();
        }
        if self.editor_texts != self.cfg.editor_texts {
            self.cfg.editor_texts = self.editor_texts.clone();
            self.save_config();
        }
        // The overlaps make the sequence shorter than the sum of its clips.
        let (_, span_total) = crate::app::timeline_spans(&self.editor_timeline, &self.editor_transitions);
        let total: f32 = span_total.max(1.0);
        let dt = ui.input(|i| i.stable_dt);

        // Animated demo (LOCAL_LLM_EDITOR_DEMO_TRANSITION_ANIM): the crossfade handle springs to
        // its target with one fixed step per frame, so a recorded sequence is reproducible.
        // The saved-frame counter drives it while a sequence is captured (egui may run several
        // passes per painted frame), the pass counter otherwise.
        if let Some(demo) = self.editor_crossfade_demo
            && let Some(t) = self.editor_transitions.first().cloned()
        {
            let frame = match &self.shot_seq {
                Some(seq) => seq.saved.load(std::sync::atomic::Ordering::SeqCst),
                None => self.editor_demo_frame,
            };
            let max = crate::app::crossfade_max(&self.editor_timeline, t.after);
            let (p, v) = crate::app::crossfade_demo_pos(frame, demo.start, demo.target, max);
            self.editor_transitions[0].seconds = p;
            self.editor_crossfade_vel.resize(1, 0.0);
            self.editor_crossfade_vel[0] = v;
            self.editor_demo_frame += 1;
            // Keep the in-memory config in step without writing it every frame.
            self.cfg.editor_transitions = self.editor_transitions.clone();
        }

        // Transport and nudge keys, unless a text field has focus: Space plays, S splits,
        // M drops a marker, Home/End jump, and the arrows nudge by one frame (Shift: five).
        if !ui.ctx().egui_wants_keyboard_input() {
            let mut nudge = 0i32;
            let mut split = false;
            let mut marker = false;
            let mut play = false;
            let mut home = false;
            let mut end = false;
            let mut delete = false;
            ui.input_mut(|i| {
                if i.consume_key(egui::Modifiers::SHIFT, egui::Key::ArrowLeft) { nudge = -5; }
                else if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft) { nudge = -1; }
                if i.consume_key(egui::Modifiers::SHIFT, egui::Key::ArrowRight) { nudge = 5; }
                else if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight) { nudge = 1; }
                split = i.consume_key(egui::Modifiers::NONE, egui::Key::S);
                marker = i.consume_key(egui::Modifiers::NONE, egui::Key::M);
                play = i.consume_key(egui::Modifiers::NONE, egui::Key::Space);
                home = i.consume_key(egui::Modifiers::NONE, egui::Key::Home);
                end = i.consume_key(egui::Modifiers::NONE, egui::Key::End);
                delete = i.consume_key(egui::Modifiers::NONE, egui::Key::Delete)
                    || i.consume_key(egui::Modifiers::NONE, egui::Key::Backspace);
            });
            if play {
                self.toggle_playback();
            }
            if home {
                self.editor_playhead_target = 0.0;
                self.editor_playing = false;
            }
            if end {
                self.editor_playhead_target = 1.0;
                self.editor_playing = false;
            }
            if split {
                self.split_selected_at_playhead(total);
            }
            if marker && crate::app::add_marker(&mut self.editor_markers, self.editor_playhead, total, self.editor_fps) {
                self.editor_marker_bounce = 1.0;
            }
            if nudge != 0 {
                if let Some(i) = self.editor_selected_clip {
                    if let Some(c) = self.editor_timeline.get_mut(i) {
                        c.seconds = crate::app::nudge_frames(c.seconds, nudge, self.editor_fps);
                        self.editor_trim_bounce = 1.0;
                    }
                } else {
                    self.editor_playhead_target = crate::app::nudge_playhead(self.editor_playhead_target, nudge, self.editor_fps, total);
                    self.editor_playhead_vel = 0.0;
                }
            }
            if delete {
                // Delete removes the selected text overlay, else the selected clip.
                if let Some(i) = self.editor_selected_text.take() {
                    if i < self.editor_texts.len() {
                        self.editor_texts.remove(i);
                    }
                } else if let Some(i) = self.editor_selected_clip.filter(|i| *i < self.editor_timeline.len()) {
                    self.editor_timeline.remove(i);
                    self.forget_clip_fades(i);
                    self.editor_selected_clip = if self.editor_timeline.is_empty() {
                        None
                    } else {
                        Some(i.min(self.editor_timeline.len() - 1))
                    };
                }
            }
        }

        // Playback physics: the playhead is a spring chasing its target, so play, scrubs and jumps
        // all settle with the same little overshoot.
        if self.editor_playing {
            let rate = self.editor_playback_rate;
            self.editor_playhead_target = crate::app::advance_playhead(self.editor_playhead_target, dt, rate, total);
            if self.editor_loop_enabled && self.editor_playhead_target >= self.editor_loop_out {
                self.editor_playhead_target = self.editor_loop_in;
                self.editor_playhead = self.editor_loop_in;
                self.editor_playhead_vel = 0.0;
                self.editor_snap_flash = 1.0;
            } else if self.editor_playhead_target >= 1.0 {
                self.editor_playing = false;
            }
        }
        let (p, v) = crate::app::spring_step(self.editor_playhead, self.editor_playhead_vel, self.editor_playhead_target, dt);
        self.editor_playhead = p;
        self.editor_playhead_vel = v;

        self.studio_header(ui);
        ui.add_space(8.0);

        // Real panels instead of hand-placed columns: each one reserves its space and clips its
        // content, so the inspector can never be pushed off the page.
        let avail_w = ui.available_width();
        let timeline_h = (ui.available_height() * 0.42).clamp(200.0, 380.0);
        let left_w = (avail_w * 0.19).clamp(180.0, 250.0);
        let right_w = (avail_w * 0.27).clamp(260.0, 340.0);
        let panel_frame = egui::Frame::new().inner_margin(egui::Margin::ZERO).fill(egui::Color32::TRANSPARENT);
        let gap_right = egui::Frame::new().inner_margin(egui::Margin { left: 0, right: 8, top: 0, bottom: 0 }).fill(egui::Color32::TRANSPARENT);
        let gap_left = egui::Frame::new().inner_margin(egui::Margin { left: 8, right: 0, top: 0, bottom: 0 }).fill(egui::Color32::TRANSPARENT);
        let gap_top = egui::Frame::new().inner_margin(egui::Margin { left: 0, right: 0, top: 8, bottom: 0 }).fill(egui::Color32::TRANSPARENT);

        let timeline = egui::Panel::bottom("studio_timeline_panel")
            .resizable(false)
            .exact_size(timeline_h)
            .frame(gap_top)
            .show(ui, |ui| self.studio_timeline(ui, ui.available_height(), total));
        self.tutorial_rects.insert(Area::Timeline, timeline.response.rect);
        let media = egui::Panel::left("studio_media_panel")
            .resizable(false)
            .exact_size(left_w)
            .frame(gap_right)
            .show(ui, |ui| self.studio_media_bin(ui, ui.available_height()));
        self.tutorial_rects.insert(Area::MediaBin, media.response.rect);
        let inspector = egui::Panel::right("studio_inspector_panel")
            .resizable(false)
            .exact_size(right_w)
            .frame(gap_left)
            .show(ui, |ui| self.studio_inspector(ui, ui.available_height(), total));
        self.tutorial_rects.insert(Area::Inspector, inspector.response.rect);
        let monitor = egui::CentralPanel::default()
            .frame(panel_frame)
            .show(ui, |ui| self.studio_monitor(ui, ui.available_height(), total));
        self.tutorial_rects.insert(Area::Monitor, monitor.response.rect);
    }

    /// Title, workspace and the three editing modes, always in one compact bar.
    fn studio_header(&mut self, ui: &mut egui::Ui) {
        let ws = self.active_workspace();
        egui::Frame::new()
            .fill(crate::theme::surface())
            .stroke(egui::Stroke::new(1.0, crate::theme::border()))
            .corner_radius(10)
            .inner_margin(egui::Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.add(icons::MOVIE_OPEN_PLAY.image(20.0, accent()));
                    ui.label(RichText::new("STUDIO").size(17.0).strong().color(text()));
                    if let Some(w) = &ws {
                        ui.label(RichText::new(format!("· {}", w.name)).size(13.0).color(muted()));
                    } else {
                        ui.label(RichText::new("· no workspace").size(13.0).color(amber()));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui::button(ui, icons::COG, "Preferences").clicked() {
                            self.select(crate::config::Page::Preferences);
                        }
                        if ui::button(ui, icons::FOLDER_OPEN, "Open folder").clicked()
                            && let Some(w) = &ws {
                            crate::sys::open(std::path::Path::new(&w.path));
                        }
                        if ui::button(ui, icons::FILE_MULTIPLE, "Open project")
                            .on_hover_text("Load an editor project file (the JSON the editor MCP edits)")
                            .clicked()
                            && let Some(path) = rfd::FileDialog::new()
                                .set_title("Open editor project")
                                .add_filter("Editor project", &["json"])
                                .pick_file()
                        {
                            match self.load_editor_project(&path) {
                                Ok(()) => self.notify(format!("Opened project {}", path.display()), false),
                                Err(e) => self.notify(e, true),
                            }
                        }
                    });
                });
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Editing mode").small().color(muted()));
                    for (key, label) in MODES {
                        let selected = self.cfg.forms.editor.mode == key;
                        if ui.selectable_label(selected, label).clicked() {
                            self.cfg.forms.editor.mode = key.to_string();
                        }
                    }
                    ui.label(RichText::new(mode_hint(&self.cfg.forms.editor.mode)).small().color(accent()));
                });
                if let Some(project) = &self.editor_project {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Project").small().strong().color(accent()));
                        let name = project.path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| project.path.display().to_string());
                        ui.label(RichText::new(name).small().color(text()));
                        ui.label(RichText::new(format!(
                            "{} clip(s) · {} transition(s) · {} text(s){}",
                            self.editor_timeline.len(),
                            self.editor_transitions.len(),
                            self.editor_texts.len(),
                            if project.exports > 0 { format!(" · {} export(s)", project.exports) } else { String::new() },
                        )).small().color(muted()));
                    });
                }
            });
    }

    /// Workspace assets and the AI tools, in a scrollable rail.
    fn studio_media_bin(&mut self, ui: &mut egui::Ui, h: f32) {
        let ws = self.active_workspace();

        // Asset list refreshed lazily; reading the folder every frame would hit the disk 60x/s.
        let now = Instant::now();
        if self.editor_media_at.is_none_or(|t| now.duration_since(t).as_secs_f32() > 2.0) {
            self.editor_media_at = Some(now);
            self.editor_media.clear();
            if let Some(w) = &ws
                && let Ok(rd) = std::fs::read_dir(&w.assets_dir) {
                for e in rd.flatten().take(80) {
                    let p = e.path();
                    if p.is_file() {
                        let name = p.file_name().and_then(|x| x.to_str()).unwrap_or("?").to_string();
                        let size = e.metadata().map(|m| m.len()).unwrap_or(0);
                        self.editor_media.push((name, size));
                    }
                }
                self.editor_media.sort_by_key(|a| a.0.to_lowercase());
            }
        }

        ui::card(ui, |ui| {
            ui::card_title(ui, icons::FOLDER_OPEN, "Media bin", None);
            let mut add_media: Option<String> = None;
            egui::ScrollArea::vertical()
                .id_salt("media_bin_scroll")
                .max_height((h - 34.0).max(90.0))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if let Some(w) = &ws {
                        ui.label(RichText::new(&w.name).strong());
                        ui.add(egui::Label::new(RichText::new(&w.path).small().color(muted())).truncate());
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            if ui::button(ui, icons::PLUS, "Import").clicked()
                                && let Some(files) = rfd::FileDialog::new().set_title("Import media").pick_files() {
                                let dst = std::path::PathBuf::from(&w.assets_dir);
                                let _ = std::fs::create_dir_all(&dst);
                                for f in files {
                                    if let Some(name) = f.file_name() {
                                        let _ = std::fs::copy(&f, dst.join(name));
                                    }
                                }
                                self.editor_media_at = None;
                                self.notify("Imported media into workspace assets.".to_string(), false);
                            }
                            if ui.small_button("Open assets").clicked() {
                                let _ = std::fs::create_dir_all(&w.assets_dir);
                                crate::sys::open(std::path::Path::new(&w.assets_dir));
                            }
                        });
                        ui.add_space(6.0);
                        ui.label(RichText::new(format!("Assets ({})", self.editor_media.len())).small().strong());
                        if self.editor_media.is_empty() {
                            ui.label(RichText::new("No assets yet — import video, audio or images.").small().color(muted()));
                        }
                        for (name, size) in &self.editor_media {
                            ui.horizontal(|ui| {
                                let label = egui::Label::new(RichText::new(name).small()).truncate();
                                if ui.add(label).on_hover_text(name).clicked() {
                                    add_media = Some(name.clone());
                                }
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.small_button("+").on_hover_text("Add to timeline").clicked() {
                                        add_media = Some(name.clone());
                                    }
                                    ui.label(RichText::new(crate::sys::human(*size)).small().color(muted()));
                                });
                            });
                        }
                    } else {
                        ui.label(RichText::new("No workspace selected").color(amber()));
                        if ui::button(ui, icons::FOLDER_OPEN, "Choose workspace").clicked() {
                            self.select(crate::config::Page::Home);
                        }
                    }

                    ui.add_space(8.0);
                    ui.separator();
                    ui.label(RichText::new("AI tools").small().strong());
                    for (label, flow) in [
                        ("Captions / subtitles", FlowId::Captions),
                        ("Audio cleanup + mix", FlowId::AudioMix),
                        ("Thumbnail / poster", FlowId::Thumbnail),
                        ("Chapters / highlights", FlowId::Chapters),
                        ("Social export pack", FlowId::SocialExport),
                    ] {
                        if ui.selectable_label(false, label).clicked() {
                            self.select(crate::config::Page::Flow(flow));
                        }
                    }
                });

            if let Some(name) = add_media {
                let path = ws.as_ref().map(|w| std::path::PathBuf::from(&w.assets_dir).join(&name));
                self.editor_timeline.push(crate::app::EditorClip {
                    name,
                    seconds: 5.0,
                    speed: 1.0,
                    muted: false,
                    solo: false,
                    path,
                });
                self.editor_selected_clip = Some(self.editor_timeline.len().saturating_sub(1));
                self.editor_select_pulse = 1.0;
            }
        });
    }

    /// 16:9 program monitor plus the transport controls.
    fn studio_monitor(&mut self, ui: &mut egui::Ui, h: f32, total: f32) {
        // The selected clip's frame at the playhead, cached per (clip, half second). Any failure
        // just leaves the animated indicator.
        if let Some(i) = self.editor_selected_clip {
            let (spans, _) = crate::app::timeline_spans(&self.editor_timeline, &self.editor_transitions);
            let start = spans.get(i).map(|s| s.0).unwrap_or(0.0);
            let (path, seconds) = match self.editor_timeline.get(i) {
                Some(c) => (c.path.clone(), c.seconds),
                None => (None, 0.0),
            };
            if let Some(path) = path {
                let at = crate::app::frame_time(self.editor_playhead, total, start, seconds);
                let bucket = (at * 2.0) as u32;
                if self.editor_frame.as_ref().is_none_or(|(ci, b, _, _)| *ci != i || *b != bucket) {
                    self.editor_frame = None;
                    let dir = std::env::temp_dir().join("local-llm-frames");
                    if let Ok(png) = local_llm_media::extract::frame_opts(&path, at, &dir, crate::app::proxy_max_width(self.cfg.preferences.preview_proxy), self.cfg.preferences.hw_accel)
                        && let Ok(img) = image::open(&png)
                    {
                        let rgba = img.to_rgba8();
                        let (w, hgt) = rgba.dimensions();
                        let color = egui::ColorImage::from_rgba_unmultiplied([w as usize, hgt as usize], rgba.as_raw());
                        let tex = ui.ctx().load_texture(format!("editor_frame_{i}_{bucket}"), color, egui::TextureOptions::LINEAR);
                        self.editor_frame = Some((i, bucket, tex, w as f32 / hgt.max(1) as f32));
                    }
                }
            }
        }
        ui::card(ui, |ui| {
            ui::card_title(ui, icons::MOVIE_OPEN_PLAY, "Program monitor", Some("preview"));
            let preview_h = (h - 118.0).max(140.0);
            let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), preview_h), egui::Sense::hover());
            let p = ui.painter_at(rect);
            p.rect_filled(rect, 10.0, egui::Color32::from_rgb(10, 12, 16));
            p.rect_stroke(rect, 10.0, egui::Stroke::new(1.0, egui::Color32::from_rgb(55, 65, 80)), egui::StrokeKind::Inside);

            // Letterbox a 16:9 frame inside whatever space the column got.
            let avail = rect.shrink(12.0);
            let (fw, fh) = if avail.width() / avail.height().max(1.0) > 16.0 / 9.0 {
                (avail.height() * 16.0 / 9.0, avail.height())
            } else {
                (avail.width(), avail.width() * 9.0 / 16.0)
            };
            let frame = egui::Rect::from_center_size(avail.center(), egui::vec2(fw, fh));
            p.rect_filled(frame, 6.0, egui::Color32::from_rgb(6, 8, 12));
            p.rect_stroke(frame, 6.0, egui::Stroke::new(1.0, egui::Color32::from_rgb(46, 56, 70)), egui::StrokeKind::Inside);
            // Rule-of-thirds guides, very faint, like a real monitor overlay.
            for i in 1..3 {
                let x = frame.left() + fw * i as f32 / 3.0;
                let y = frame.top() + fh * i as f32 / 3.0;
                p.line_segment([egui::pos2(x, frame.top()), egui::pos2(x, frame.bottom())], egui::Stroke::new(1.0, egui::Color32::from_white_alpha(10)));
                p.line_segment([egui::pos2(frame.left(), y), egui::pos2(frame.right(), y)], egui::Stroke::new(1.0, egui::Color32::from_white_alpha(10)));
            }

            if let Some((_, _, tex, aspect)) = &self.editor_frame {
                // Letterbox: the image keeps its own aspect ratio inside the 16:9 frame.
                let aspect = *aspect;
                let target = if frame.width() / frame.height().max(1.0) > aspect {
                    egui::Rect::from_center_size(frame.center(), egui::vec2(frame.height() * aspect, frame.height()))
                } else {
                    egui::Rect::from_center_size(frame.center(), egui::vec2(frame.width(), frame.width() / aspect))
                };
                p.image(tex.id(), target, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
            } else {
                // Animated stand-in until a frame is decoded.
                let t = ui.input(|i| i.time) as f32;
                let cx = frame.center().x + (t * 0.8).sin() * fw * 0.12;
                let cy = frame.center().y + (t * 1.2).cos() * fh * 0.10;
                let radius = fh * 0.18;
                p.circle_filled(egui::pos2(cx, cy), radius, accent().gamma_multiply(0.22));
                p.circle_stroke(egui::pos2(cx, cy), radius, egui::Stroke::new(2.0, accent()));
            }
            // The selected text overlay, animated like its drawtext would be.
            if let Some(t) = self.editor_selected_text.and_then(|i| self.editor_texts.get(i))
                && t.end > t.start
            {
                let at = self.editor_playhead * total;
                if (t.start..=t.end).contains(&at) {
                    let progress = ((at - t.start) / (t.end - t.start)).clamp(0.0, 1.0);
                    // Output pixels -> monitor pixels (the project frame is 1920 wide).
                    let scale = frame.width() / 1920.0;
                    let size = (t.font_size as f32 * scale).max(8.0);
                    let offset = crate::app::text_offset(t.anim, progress, size * 2.0);
                    let pos = egui::pos2(frame.left() + t.x as f32 * scale + offset, frame.top() + t.y as f32 * scale);
                    let alpha = crate::app::text_alpha(t.anim, progress);
                    let shown: String = match t.anim {
                        local_llm_media::text::TextAnim::Typewriter => {
                            let chars: Vec<char> = t.text.chars().collect();
                            let n = ((progress * chars.len() as f32).ceil() as usize).clamp(1, chars.len().max(1));
                            chars[..n.min(chars.len())].iter().collect()
                        }
                        _ => t.text.clone(),
                    };
                    if !shown.is_empty() {
                        p.with_clip_rect(frame).text(
                            pos,
                            egui::Align2::LEFT_TOP,
                            shown,
                            egui::FontId::proportional(size),
                            text_color(&t.color).gamma_multiply(alpha),
                        );
                    }
                }
            }
            // Chrome labels sit just above the frame, so a text overlay in the frame never runs
            // under them.
            p.text(egui::pos2(frame.left(), frame.top() - 2.0), egui::Align2::LEFT_BOTTOM, "PROGRAM", egui::FontId::proportional(10.0), muted());
            if crate::sys::mock_mode() {
                p.text(egui::pos2(frame.right(), frame.top() - 2.0), egui::Align2::RIGHT_BOTTOM, "MOCK MODE", egui::FontId::proportional(10.0), amber());
            }
            let tc = format_timecode(self.editor_playhead * total);
            p.text(frame.left_bottom() + egui::vec2(10.0, -9.0), egui::Align2::LEFT_BOTTOM, tc, egui::FontId::monospace(15.0), egui::Color32::WHITE);
            p.text(frame.right_bottom() + egui::vec2(-10.0, -9.0), egui::Align2::RIGHT_BOTTOM, format!("{:.0}%", self.editor_playhead * 100.0), egui::FontId::monospace(13.0), amber());
            // Progress hairline along the bottom of the frame.
            let bar = egui::Rect::from_min_max(
                egui::pos2(frame.left(), frame.bottom() - 3.0),
                egui::pos2(frame.left() + fw * self.editor_playhead.clamp(0.0, 1.0), frame.bottom()),
            );
            p.rect_filled(bar, 1.0, accent());
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));

            ui.add_space(8.0);
            // Transport: icon buttons only, so the row always fits the monitor column.
            let icon_btn = |ui: &mut egui::Ui, icon: icons::Icon, tip: &str| -> bool {
                let c = ui.visuals().text_color();
                ui.add(egui::Button::image(icon.image(15.0, c)).min_size(egui::vec2(30.0, 24.0))).on_hover_text(tip).clicked()
            };
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                if icon_btn(ui, icons::PLAYLIST_PLAY, "Jump to start") {
                    self.editor_playhead_target = 0.0;
                    self.editor_playhead = 0.0;
                    self.editor_playhead_vel = 0.0;
                    self.editor_playing = false;
                }
                let play_icon = if self.editor_playing { icons::PAUSE } else { icons::PLAY };
                let play_tip = if self.editor_playing { "Pause" } else { "Play" };
                if icon_btn(ui, play_icon, play_tip) {
                    self.toggle_playback();
                }
                if icon_btn(ui, icons::PLAYLIST_PLAY, "Jump to end") {
                    self.editor_playhead_target = 1.0;
                    self.editor_playing = false;
                }
                ui.separator();
                if ui.small_button("I").on_hover_text("Set loop in").clicked() {
                    self.editor_loop_in = self.editor_playhead;
                    let (a, b) = crate::app::normalize_loop_range(self.editor_loop_in, self.editor_loop_out);
                    self.editor_loop_in = a;
                    self.editor_loop_out = b;
                    self.editor_loop_enabled = true;
                }
                if ui.small_button("O").on_hover_text("Set loop out").clicked() {
                    self.editor_loop_out = self.editor_playhead;
                    let (a, b) = crate::app::normalize_loop_range(self.editor_loop_in, self.editor_loop_out);
                    self.editor_loop_in = a;
                    self.editor_loop_out = b;
                    self.editor_loop_enabled = true;
                }
                ui.checkbox(&mut self.editor_loop_enabled, "Loop");
                ui.separator();
                if ui.small_button("M").on_hover_text("Add marker (M)").clicked()
                    && crate::app::add_marker(&mut self.editor_markers, self.editor_playhead, total, self.editor_fps) {
                    self.editor_marker_bounce = 1.0;
                }
                if ui.small_button("◀M").on_hover_text("Previous marker").clicked()
                    && let Some(m) = crate::app::nearest_marker(&self.editor_markers, self.editor_playhead, -1) {
                    self.editor_playhead_target = m;
                    self.editor_playhead_vel = 0.0;
                    self.editor_marker_bounce = 1.0;
                }
                if ui.small_button("M▶").on_hover_text("Next marker").clicked()
                    && let Some(m) = crate::app::nearest_marker(&self.editor_markers, self.editor_playhead, 1) {
                    self.editor_playhead_target = m;
                    self.editor_playhead_vel = 0.0;
                    self.editor_marker_bounce = 1.0;
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.label(RichText::new(format_timecode(self.editor_playhead * total)).monospace().color(if self.editor_playing { green() } else { text() }));
                ui.label(RichText::new(format!("/ {}", format_timecode(total))).monospace().color(muted()));
                if self.editor_playing {
                    ui.colored_label(green(), "● LIVE");
                }
                if self.editor_loop_enabled {
                    ui.label(RichText::new(format!("loop [{} – {}]", format_timecode(self.editor_loop_in * total), format_timecode(self.editor_loop_out * total))).small().color(accent()));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    for rate in [2.0_f32, 1.0, 0.5] {
                        let selected = (self.editor_playback_rate - rate).abs() < 0.01;
                        if ui.selectable_label(selected, format!("{rate}x")).clicked() {
                            self.editor_playback_rate = rate;
                        }
                    }
                    ui.label(RichText::new("Rate").small().color(muted()));
                });
            });
        });
    }

    /// Clip properties, export queue, AI plan and meters — everything you change while editing.
    fn studio_inspector(&mut self, ui: &mut egui::Ui, h: f32, total: f32) {
        // The inspector is the narrowest panel: keep sliders and combos inside it.
        ui.spacing_mut().slider_width = (ui.available_width() - 120.0).max(48.0);
        egui::ScrollArea::vertical()
            .id_salt("inspector_scroll")
            .max_height(h)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(8.0);
                ui::card(ui, |ui| {
                    ui::card_title(ui, icons::TUNE, "Live meters", Some("selected clip"));
                    // Decode the selected clip's audio once per selection.
                    if self.editor_levels_clip != self.editor_selected_clip {
                        self.editor_levels_clip = self.editor_selected_clip;
                        self.editor_levels = self
                            .editor_selected_clip
                            .and_then(|i| self.editor_timeline.get(i))
                            .and_then(|c| c.path.clone())
                            .map(|p| {
                                let levels = local_llm_media::levels::levels(&p, 18, 2.0).unwrap_or_default();
                                (p, levels)
                            });
                    }
                    let real = self.editor_levels.as_ref().map(|(_, l)| l.clone()).unwrap_or_default();
                    if real.is_empty() {
                        ui.label(RichText::new("Select a clip from the media bin for real levels.").small().color(muted()));
                    }
                    let t = ui.input(|i| i.time) as f32;
                    let (mrect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 30.0), egui::Sense::hover());
                    let mp = ui.painter_at(mrect);
                    mp.rect_filled(mrect, 6.0, egui::Color32::from_rgb(12, 14, 18));
                    let bars = 18;
                    let bw = (mrect.width() - 8.0) / bars as f32;
                    for i in 0..bars {
                        let phase = t * 6.0 + i as f32 * 0.55;
                        let idle = (phase.sin() * 0.5 + 0.5) * (0.45 + ((t * 1.7 + i as f32 * 0.2).cos() * 0.5 + 0.5) * 0.55);
                        let level = real.get(i).copied().map(|v| v * (0.85 + 0.15 * (t * 5.0 + i as f32).sin())).unwrap_or(idle);
                        let hgt = (mrect.height() - 8.0) * level;
                        let r = egui::Rect::from_min_max(
                            egui::pos2(mrect.left() + 4.0 + i as f32 * bw, mrect.bottom() - 4.0 - hgt),
                            egui::pos2(mrect.left() + 4.0 + (i + 1) as f32 * bw - 2.0, mrect.bottom() - 4.0),
                        );
                        let c = if level > 0.85 { amber() } else { green() };
                        mp.rect_filled(r, 2.0, c.gamma_multiply(0.9));
                    }
                    ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
                });
                ui.add_space(8.0);
                ui::card(ui, |ui| {
                    ui::card_title(ui, icons::PLAYLIST_PLAY, "Export", Some("timeline -> mp4"));
                    let clips: Vec<std::path::PathBuf> = self.editor_timeline.iter().filter_map(|c| c.path.clone()).collect();
                    let has_media = !clips.is_empty();
                    let mut render = false;
                    if ui::button_enabled(ui, has_media && !self.editor_rendering(), icons::PLAY, "Render timeline")
                        .on_hover_text("Joins the timeline's media files in order into one mp4 with local-llm-tools")
                        .clicked()
                    {
                        render = true;
                    }
                    if !has_media {
                        ui.label(RichText::new("Add media from the bin to the timeline first.").small().color(muted()));
                    } else {
                        ui.label(RichText::new(format!("{} clip(s) from the bin · {} skipped", clips.len(), self.editor_timeline.len() - clips.len())).small().color(muted()));
                    }
                    if render {
                        self.render_timeline();
                    }
                    if let Some(h) = self.jobs.get(&FlowId::Editor).cloned() {
                        let (state, fraction, elapsed) = {
                            let job = h.job.lock().unwrap();
                            (job.state.clone(), job.progress.fraction(), job.started.elapsed())
                        };
                        let (label, color) = match &state {
                            crate::jobs::State::Running => (format!("rendering · {:.0}s", elapsed.as_secs_f32()), accent()),
                            crate::jobs::State::Finished(0) => ("done".to_string(), green()),
                            crate::jobs::State::Finished(_) | crate::jobs::State::Failed(_) => ("failed - see the log in Queue".to_string(), red()),
                            crate::jobs::State::Cancelled => ("cancelled".to_string(), amber()),
                        };
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(label).small().color(color));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if matches!(state, crate::jobs::State::Running) && ui.small_button("Cancel").clicked() {
                                    h.cancel();
                                }
                            });
                        });
                        render_progress(ui, fraction);
                        if matches!(state, crate::jobs::State::Finished(0)) && ui.small_button("Open exports folder").clicked()
                            && let Some(dir) = self.workspace_dir().map(|d| crate::config::WorkspaceSettings::load(&d).exports_dir)
                        {
                            crate::sys::open(std::path::Path::new(&dir));
                        }
                    }
                });

                ui.add_space(8.0);
                ui::card(ui, |ui| {
                    ui::card_title(ui, icons::BOOKMARK_OUTLINE, "Markers", Some("jump · delete"));
                    let mut jump: Option<f32> = None;
                    let mut remove: Option<usize> = None;
                    if self.editor_loop_enabled {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Region").small().color(accent()));
                            if ui.small_button(format!("{} – {}", format_timecode(self.editor_loop_in * total), format_timecode(self.editor_loop_out * total))).on_hover_text("Jump to the loop in").clicked() {
                                jump = Some(self.editor_loop_in);
                            }
                        });
                    }
                    if self.editor_markers.is_empty() {
                        ui.label(RichText::new("Press M at the playhead to drop a marker.").small().color(muted()));
                    }
                    for (i, m) in self.editor_markers.iter().enumerate() {
                        ui.horizontal(|ui| {
                            let here = (self.editor_playhead - *m).abs() < 0.002;
                            if ui.selectable_label(here, format!("{}  {}", i + 1, format_timecode(*m * total))).on_hover_text("Jump to marker").clicked() {
                                jump = Some(*m);
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("x").on_hover_text("Delete marker").clicked() {
                                    remove = Some(i);
                                }
                                ui.label(RichText::new(format!("{:.1}%", m * 100.0)).small().color(muted()));
                            });
                        });
                    }
                    if !self.editor_markers.is_empty() && ui.small_button("Clear all").clicked() {
                        self.editor_markers.clear();
                    }
                    if let Some(m) = jump {
                        self.editor_playhead_target = m;
                        self.editor_playhead_vel = 0.0;
                        self.editor_playing = false;
                        self.editor_marker_bounce = 1.0;
                    }
                    if let Some(i) = remove
                        && i < self.editor_markers.len() {
                        self.editor_markers.remove(i);
                    }
                });

                ui.add_space(8.0);
                ui::card(ui, |ui| {
                    ui::card_title(ui, icons::ROBOT, "AI plan", Some("assistant"));
                    if ui::button(ui, icons::ROBOT, "Generate suggestions").clicked() {
                        self.editor_plan = crate::app::plan_from_timeline(&self.editor_timeline, total);
                    }
                    for step in &self.editor_plan {
                        ui.label(RichText::new(format!("• {step}")).small());
                    }
                    if self.editor_plan.is_empty() {
                        ui.label(RichText::new("No plan yet").small().color(muted()));
                    }
                });

                ui::card(ui, |ui| {
                    ui::card_title(ui, icons::TUNE, "Inspector", Some("clip"));
                    let mode = self.cfg.forms.editor.mode.clone();
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Mode").small().color(muted()));
                        let combo_w = (ui.available_width() - 8.0).max(48.0);
                        egui::ComboBox::from_id_salt("editor_mode")
                            .selected_text(mode_name(&mode))
                            .width(combo_w)
                            .show_ui(ui, |ui| {
                                for (key, label) in MODES {
                                    ui.selectable_value(&mut self.cfg.forms.editor.mode, key.to_string(), label);
                                }
                            });
                    });
                    ui.checkbox(&mut self.editor_snap, "Magnetic snap");
                    ui.add(egui::Slider::new(&mut self.editor_zoom, 0.5..=3.0).text("Zoom"));
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Frame rate").small().color(muted()));
                        for fps in [24.0_f32, 25.0, 30.0, 60.0] {
                            if ui.selectable_label((self.editor_fps - fps).abs() < 0.1, format!("{fps:.0}")).on_hover_text("Frame grid for nudging").clicked() {
                                self.editor_fps = fps;
                            }
                        }
                    });
                    ui.separator();
                    if let Some(i) = self.editor_selected_clip
                        && let Some(c) = self.editor_timeline.get_mut(i) {
                        ui.label(RichText::new(format!("Selected: {}", c.name)).strong());
                        ui.horizontal(|ui| {
                            ui.label("Name");
                            // An infinite desired width pushed the row past the inspector.
                            let w = (ui.available_width() - 4.0).max(40.0);
                            ui.add_sized([w, 20.0], egui::TextEdit::singleline(&mut c.name));
                        });
                        ui.add(egui::Slider::new(&mut c.seconds, 0.5..=120.0).text("s"));
                        ui.horizontal_wrapped(|ui| {
                            if ui.small_button("◀ frame").on_hover_text("Shorten by one frame (←)").clicked() {
                                c.seconds = crate::app::nudge_frames(c.seconds, -1, self.editor_fps);
                            }
                            ui.label(RichText::new(format!("{:.0} fps", self.editor_fps)).small().color(muted()));
                            if ui.small_button("frame ▶").on_hover_text("Lengthen by one frame (→)").clicked() {
                                c.seconds = crate::app::nudge_frames(c.seconds, 1, self.editor_fps);
                            }
                            if ui.small_button("Quantize").on_hover_text("Round the duration to the frame grid").clicked() {
                                c.seconds = crate::app::quantize_to_frame(c.seconds, self.editor_fps);
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Speed");
                            for speed in [0.5_f32, 1.0, 2.0] {
                                if ui.small_button(format!("{speed}x")).clicked() {
                                    c.speed = speed;
                                }
                            }
                            ui.add(egui::DragValue::new(&mut c.speed).speed(0.01).range(0.25..=4.0).suffix("x"));
                        });
                        c.speed = crate::app::clamp_clip_speed(c.speed);
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut c.muted, "Mute");
                            ui.checkbox(&mut c.solo, "Solo");
                        });
                    } else {
                        ui.label(RichText::new("No clip selected — click one in the timeline.").small().color(muted()));
                    }
                });

                ui.add_space(8.0);
                ui::card(ui, |ui| {
                    ui::card_title(ui, icons::TUNE, "Text overlay", Some("lane"));
                    let Some(i) = self.editor_selected_text else {
                        ui.label(RichText::new("Select a text block on the text lane, or add one with + Text.").small().color(muted()));
                        return;
                    };
                    if self.editor_texts.get(i).is_none() {
                        self.editor_selected_text = None;
                        return;
                    }
                    let playhead = self.editor_playhead * total;
                    let t = &mut self.editor_texts[i];
                    ui.horizontal(|ui| {
                        ui.label("Text");
                        let w = (ui.available_width() - 4.0).max(40.0);
                        ui.add_sized([w, 20.0], egui::TextEdit::singleline(&mut t.text));
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Window").small().color(muted()));
                        ui.add(egui::DragValue::new(&mut t.start).speed(0.05).range(0.0..=total.max(0.5)).suffix("s"));
                        ui.label("–");
                        ui.add(egui::DragValue::new(&mut t.end).speed(0.05).range(0.0..=total.max(0.5)).suffix("s"));
                    });
                    if t.end <= t.start {
                        t.end = t.start + 0.5;
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Size").small().color(muted()));
                        ui.add(egui::DragValue::new(&mut t.font_size).range(8..=200));
                        ui.label(RichText::new("Color").small().color(muted()));
                        ui.add_sized([80.0, 20.0], egui::TextEdit::singleline(&mut t.color));
                        let (swatch, _) = ui.allocate_exact_size(egui::vec2(18.0, 14.0), egui::Sense::hover());
                        ui.painter().rect_filled(swatch, 3.0, text_color(&t.color));
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Animation").small().color(muted()));
                        egui::ComboBox::from_id_salt("editor_text_anim")
                            .selected_text(anim_name(t.anim))
                            .width((ui.available_width() - 8.0).max(48.0))
                            .show_ui(ui, |ui| {
                                for anim in [
                                    local_llm_media::text::TextAnim::Fade,
                                    local_llm_media::text::TextAnim::SlideLeft,
                                    local_llm_media::text::TextAnim::Typewriter,
                                ] {
                                    ui.selectable_value(&mut t.anim, anim, anim_name(anim));
                                }
                            });
                    });
                    let mut delete = false;
                    ui.horizontal_wrapped(|ui| {
                        if ui.small_button("At playhead").on_hover_text("Move the text window to start at the playhead").clicked() {
                            let len = (t.end - t.start).max(0.5);
                            t.start = playhead.clamp(0.0, total.max(0.5));
                            t.end = t.start + len;
                        }
                        if ui.small_button("Delete").clicked() {
                            delete = true;
                        }
                    });
                    if delete {
                        self.editor_texts.remove(i);
                        self.editor_selected_text = None;
                    }
                });

            });
    }

    /// The timeline card: ruler, clips, loop range, markers, playhead, minimap and the clip strip.
    fn studio_timeline(&mut self, ui: &mut egui::Ui, h: f32, total: f32) {
        let dt = ui.input(|i| i.stable_dt);
        ui::card(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui::card_title(ui, icons::PLAYLIST_PLAY, "Timeline", None);
                if ui.small_button("+ Clip").clicked() {
                    self.editor_timeline.push(crate::app::EditorClip {
                        name: format!("Clip {}", self.editor_timeline.len() + 1),
                        seconds: 5.0,
                        speed: 1.0,
                        muted: false,
                        solo: false,
                        path: None,
                    });
                }
                if ui.small_button("+ Text").on_hover_text("Add a text overlay at the playhead").clicked() {
                    let start = (self.editor_playhead * total).clamp(0.0, total.max(0.5));
                    let end = (start + 3.0).min(total.max(start + 0.5));
                    self.editor_texts.push(crate::app::TextClip { text: "Text".into(), start, end, ..Default::default() });
                    self.editor_selected_text = Some(self.editor_texts.len() - 1);
                    self.editor_selected_clip = None;
                }
                if ui.small_button("Split").on_hover_text("Split the selected clip at the playhead (S)").clicked() {
                    self.split_selected_at_playhead(total);
                }
                if let Some(i) = self.editor_selected_clip
                    && i + 1 < self.editor_timeline.len() {
                    let has = self.editor_transitions.iter().any(|t| t.after == i);
                    let label = if has { "− Fade" } else { "+ Fade" };
                    if ui.small_button(label).on_hover_text("Crossfade between the selected clip and the next").clicked() {
                        if has {
                            self.editor_transitions.retain(|t| t.after != i);
                            self.editor_crossfade_drag = None;
                        } else {
                            let max = crate::app::crossfade_max(&self.editor_timeline, i);
                            self.editor_transitions.push(crate::app::Transition { after: i, seconds: 0.5f32.min(max), ..Default::default() });
                            self.editor_transitions.sort_by_key(|t| t.after);
                            self.editor_crossfade_vel.resize(self.editor_transitions.len(), 0.0);
                        }
                    }
                }
                let razor_tip = "Razor: click a clip to cut it · Shift keeps left · Ctrl keeps right";
                if ui.selectable_label(self.editor_razor, "Razor").on_hover_text(razor_tip).clicked() {
                    self.editor_razor = !self.editor_razor;
                }
                if ui.small_button("Duplicate").clicked()
                    && let Some(i) = self.editor_selected_clip
                    && let Some(c) = self.editor_timeline.get(i).cloned() {
                    self.editor_timeline.insert((i + 1).min(self.editor_timeline.len()), c);
                    self.editor_selected_clip = Some(i + 1);
                    self.editor_select_pulse = 1.0;
                }
                if ui.small_button("Ripple Del").clicked()
                    && let Some(i) = self.editor_selected_clip
                    && i < self.editor_timeline.len() {
                    self.editor_timeline.remove(i);
                    self.forget_clip_fades(i);
                    self.editor_select_pulse = 1.0;
                    self.editor_selected_clip = if self.editor_timeline.is_empty() {
                        None
                    } else {
                        Some(i.min(self.editor_timeline.len() - 1))
                    };
                }
                if ui.small_button("Fit").clicked() {
                    self.editor_zoom = 1.0;
                }
                if ui.small_button("Sel").on_hover_text("Zoom to selected clip").clicked()
                    && let Some(i) = self.editor_selected_clip
                    && let Some(c) = self.editor_timeline.get(i) {
                    let frac = (c.seconds.max(0.5) / total).clamp(0.05, 1.0);
                    self.editor_zoom = (0.6 / frac).clamp(0.5, 3.0);
                }
                if ui.small_button("+ Zoom").clicked() {
                    self.editor_zoom = (self.editor_zoom + 0.25).min(3.0);
                }
                if ui.small_button("- Zoom").clicked() {
                    self.editor_zoom = (self.editor_zoom - 0.25).max(0.5);
                }
                ui.label(RichText::new(format!(
                    "{} clips{} · {}",
                    self.editor_timeline.len(),
                    if self.editor_transitions.is_empty() { String::new() } else { format!(" · {} fade(s)", self.editor_transitions.len()) },
                    format_timecode(total),
                )).small().color(muted()));
            });

            // The canvas takes what is left of the card after header, minimap and clip strip.
            let canvas_h = (h - 148.0).max(70.0);
            let timeline_w = (ui.available_width() * self.editor_zoom).max(ui.available_width());
            // Clip starts and lengths as the export sees them: also what the minimap draws.
            let (spans, _) = crate::app::timeline_spans(&self.editor_timeline, &self.editor_transitions);
            egui::ScrollArea::horizontal()
                .id_salt("timeline_scroll")
                .max_height(canvas_h + 12.0)
                .show(ui, |ui| {
                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(timeline_w, canvas_h), egui::Sense::click_and_drag());
                    let painter = ui.painter_at(rect);
                    painter.rect_filled(rect, 8.0, ui.visuals().extreme_bg_color);

                    // One handle x per crossfade (invalid ones are un-hittable).
                    let seconds_total = total.max(1.0);
                    let handle_xs: Vec<f32> = self.editor_transitions.iter().map(|t| {
                        let d = t.seconds.min(crate::app::crossfade_max(&self.editor_timeline, t.after));
                        match (spans.get(t.after), spans.get(t.after + 1)) {
                            (Some(a), Some(b)) if d > 0.0 => {
                                let left = rect.left() + rect.width() * b.0 / seconds_total;
                                let right = rect.left() + rect.width() * (a.0 + a.1) / seconds_total;
                                (left + right) * 0.5
                            }
                            _ => f32::NEG_INFINITY,
                        }
                    }).collect();
                    let handle_hit = resp
                        .hover_pos()
                        .or_else(|| resp.interact_pointer_pos())
                        .and_then(|p| crate::app::crossfade_handle_at(&handle_xs, p.x, 9.0));

                    // Layout: the clip strip, the crossfade bands over it and the text lane under
                    // it all share the same time base.
                    let strip_top = rect.top() + 24.0;
                    let text_lane = egui::Rect::from_min_max(
                        egui::pos2(rect.left(), rect.bottom() - TEXT_LANE_H - 2.0),
                        egui::pos2(rect.right(), rect.bottom() - 2.0),
                    );
                    self.tutorial_rects.insert(Area::TextLane, text_lane);
                    let strip_bottom = text_lane.top() - 4.0;
                    let pointer = resp.hover_pos().or_else(|| resp.interact_pointer_pos());
                    let text_rects: Vec<(usize, egui::Rect)> = self
                        .editor_texts
                        .iter()
                        .enumerate()
                        .filter_map(|(i, t)| {
                            let (start, end) = if t.start <= t.end { (t.start, t.end) } else { (t.end, t.start) };
                            let x1 = rect.left() + rect.width() * (start / seconds_total).clamp(0.0, 1.0);
                            let x2 = rect.left() + rect.width() * (end / seconds_total).clamp(0.0, 1.0);
                            (x2 - x1 >= 2.0).then(|| {
                                (i, egui::Rect::from_min_max(egui::pos2(x1, text_lane.top() + 1.0), egui::pos2(x2, text_lane.bottom() - 1.0)))
                            })
                        })
                        .collect();
                    let text_hit = pointer.and_then(|p| text_rects.iter().rev().find(|(_, r)| r.contains(p)).map(|(i, _)| *i));
                    let band_rects: Vec<(usize, egui::Rect)> = self
                        .editor_transitions
                        .iter()
                        .enumerate()
                        .filter_map(|(ti, t)| {
                            let d = t.seconds.min(crate::app::crossfade_max(&self.editor_timeline, t.after));
                            let (a, b) = (spans.get(t.after)?, spans.get(t.after + 1)?);
                            if d <= 0.0 {
                                return None;
                            }
                            let x1 = rect.left() + rect.width() * b.0 / seconds_total;
                            let x2 = rect.left() + rect.width() * (a.0 + a.1) / seconds_total;
                            (x2 - x1 >= 2.0).then(|| {
                                (ti, egui::Rect::from_min_max(egui::pos2(x1, strip_top + 2.0), egui::pos2(x2, strip_bottom - 2.0)))
                            })
                        })
                        .collect();
                    if let Some((_, band)) = band_rects.first() {
                        self.tutorial_rects.insert(Area::Crossfade, *band);
                    }
                    let band_hit = pointer.and_then(|p| band_rects.iter().find(|(_, r)| r.contains(p)).map(|(i, _)| *i));

                    // Ruler.
                    let step = if self.editor_zoom > 2.0 { 1.0 } else if self.editor_zoom > 1.2 { 2.0 } else { 5.0 };
                    let mut s = 0.0f32;
                    while s <= seconds_total + 0.01 {
                        let x = rect.left() + rect.width() * (s / seconds_total);
                        painter.line_segment([egui::pos2(x, rect.top()), egui::pos2(x, rect.top() + 10.0)], egui::Stroke::new(1.0, egui::Color32::from_gray(90)));
                        // The last label would run past the canvas edge: right-align it there so it stays readable.
                        let (at, align) = if x > rect.right() - 44.0 {
                            (egui::pos2(x - 2.0, rect.top() + 1.0), egui::Align2::RIGHT_TOP)
                        } else {
                            (egui::pos2(x + 2.0, rect.top() + 1.0), egui::Align2::LEFT_TOP)
                        };
                        painter.text(at, align, format_timecode(s), egui::FontId::monospace(9.0), muted());
                        s += step;
                    }

                    // Track background.
                    let track_rect = egui::Rect::from_min_max(egui::pos2(rect.left(), rect.top() + 16.0), rect.right_bottom());
                    painter.rect_filled(track_rect, 0.0, egui::Color32::from_rgb(18, 22, 30));

                    // Loop range.
                    if self.editor_loop_enabled {
                        let x1 = rect.left() + rect.width() * self.editor_loop_in.clamp(0.0, 1.0);
                        let x2 = rect.left() + rect.width() * self.editor_loop_out.clamp(0.0, 1.0);
                        let rr = egui::Rect::from_min_max(egui::pos2(x1, rect.top() + 16.0), egui::pos2(x2, rect.bottom()));
                        painter.rect_filled(rr, 0.0, accent().gamma_multiply(0.10));
                        painter.line_segment([egui::pos2(x1, rect.top() + 16.0), egui::pos2(x1, rect.bottom())], egui::Stroke::new(2.0, accent()));
                        painter.line_segment([egui::pos2(x2, rect.top() + 16.0), egui::pos2(x2, rect.bottom())], egui::Stroke::new(2.0, accent()));
                    }

                    // Scrubbing with inertia and magnetic snap (never while a handle is dragged).
                    if (resp.clicked() || resp.dragged())
                        && self.editor_trim_drag.is_none()
                        && self.editor_crossfade_drag.is_none()
                        && handle_hit.is_none()
                        && band_hit.is_none()
                        && text_hit.is_none()
                        && let Some(pos) = resp.interact_pointer_pos() {
                        let mut np = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
                        let mut marks = vec![0.0, 1.0];
                        for (start, len) in &spans {
                            marks.push((start / seconds_total).clamp(0.0, 1.0));
                            marks.push(((start + len) / seconds_total).clamp(0.0, 1.0));
                        }
                        marks.extend(self.editor_markers.iter().copied());
                        let before = np;
                        if self.editor_snap {
                            np = crate::app::snap_playhead(np, &marks, 0.015);
                        }
                        if (np - before).abs() > 0.0001 {
                            self.editor_snap_flash = 1.0;
                        }
                        self.editor_scrub_inertia = resp.drag_delta().x / rect.width().max(1.0) * 18.0;
                        self.editor_playhead_target = np;
                        self.editor_playhead_vel *= 0.35;
                        self.editor_playing = false;
                    }
                    if resp.drag_stopped() && self.editor_trim_drag.is_none() && self.editor_scrub_inertia.abs() > 0.01 {
                        self.editor_playhead_target = (self.editor_playhead_target + self.editor_scrub_inertia * 0.08).clamp(0.0, 1.0);
                    }
                    if !resp.dragged() && self.editor_trim_drag.is_none() && self.editor_scrub_inertia.abs() > 0.001 {
                        self.editor_playhead_target = (self.editor_playhead_target + self.editor_scrub_inertia * dt).clamp(0.0, 1.0);
                        self.editor_scrub_inertia = crate::app::damp_inertia(self.editor_scrub_inertia, dt);
                        ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
                    }

                    // A click on a text block selects it (the lane is the only place texts live).
                    if resp.clicked()
                        && let Some(i) = text_hit
                    {
                        self.editor_selected_text = Some(i);
                        self.editor_selected_clip = None;
                    }
                    let mut clicked_clip = None;
                    let mut razor_hit: Option<(f32, crate::app::RazorKeep)> = None;
                    let mut trim_delta: Option<(usize, f32)> = None;
                    if self.editor_select_pulse > 0.0 {
                        self.editor_select_pulse = (self.editor_select_pulse - dt * 2.8).max(0.0);
                    }
                    if self.editor_trim_bounce > 0.0 {
                        self.editor_trim_bounce = (self.editor_trim_bounce - dt * 4.0).max(0.0);
                    }
                    let any_solo = self.editor_timeline.iter().any(|c| c.solo);
                    let colors: Vec<egui::Color32> = self.editor_timeline.iter().enumerate().map(|(i, clip)| {
                        let dim = clip.muted || (any_solo && !clip.solo);
                        let base = if i % 2 == 0 { accent() } else { green() };
                        if dim { egui::Color32::from_gray(120) } else { base }
                    }).collect();
                    // How much of each clip's left edge is covered by an incoming fade, so the
                    // labels start after the overlap band instead of under its hatch.
                    let incoming: Vec<f32> = (0..self.editor_timeline.len()).map(|i| {
                        if i == 0 {
                            0.0
                        } else {
                            self.editor_transitions
                                .iter()
                                .find(|t| t.after == i - 1)
                                .map(|t| t.seconds.min(crate::app::crossfade_max(&self.editor_timeline, i - 1)))
                                .unwrap_or(0.0)
                        }
                    }).collect();
                    for (i, clip) in self.editor_timeline.iter().enumerate() {
                        let (start, len) = spans.get(i).copied().unwrap_or((0.0, clip.seconds.max(0.5)));
                        let x = rect.left() + rect.width() * start / seconds_total;
                        let w = rect.width() * len / seconds_total;
                        let r = egui::Rect::from_min_size(
                            egui::pos2(x + 2.0, strip_top),
                            egui::vec2((w - 4.0).max(24.0), (strip_bottom - strip_top - 2.0).max(14.0)),
                        );
                        let inset = if incoming[i] > 0.0 { w * incoming[i] / len.max(0.001) + 8.0 } else { 8.0 };
                        let selected = self.editor_selected_clip == Some(i);
                        let pulse = if selected { self.editor_select_pulse } else { 0.0 };
                        let bounce = if selected { self.editor_trim_bounce } else { 0.0 };
                        let dim = clip.muted || (any_solo && !clip.solo);
                        let c = colors[i];
                        let rr = if pulse > 0.0 || bounce > 0.0 { r.expand(pulse * 2.0 + bounce * 1.5) } else { r };
                        painter.rect_filled(rr, 8.0, c.gamma_multiply(if selected { 0.42 + pulse * 0.12 } else { 0.24 }));
                        painter.rect_stroke(rr, 8.0, egui::Stroke::new(if selected { 2.0 + pulse * 1.5 } else { 1.0 }, c.gamma_multiply(if selected { 1.0 } else { 0.8 })), egui::StrokeKind::Inside);
                        painter.text(r.left_top() + egui::vec2(inset, 6.0), egui::Align2::LEFT_TOP, clip.name.clone(), egui::FontId::proportional(12.0), if dim { muted() } else { text() });
                        let mut tags = format!("{:.1}s  {:.2}x", clip.seconds, clip.speed);
                        if clip.muted {
                            tags.push_str("  MUTED");
                        }
                        if clip.solo {
                            tags.push_str("  SOLO");
                        }
                        if r.height() >= 32.0 {
                            painter.text(r.left_top() + egui::vec2(inset, 24.0), egui::Align2::LEFT_TOP, tags, egui::FontId::monospace(10.0), muted());
                        }

                        // Trim handle on the right edge.
                        let handle = egui::Rect::from_min_max(egui::pos2(r.right() - 8.0, r.top() + 3.0), egui::pos2(r.right() + 2.0, r.bottom() - 3.0));
                        let hovered = resp.hover_pos().is_some_and(|p| handle.expand(2.0).contains(p));
                        painter.rect_filled(handle, 3.0, if hovered || self.editor_trim_drag == Some(i) { amber() } else { egui::Color32::from_white_alpha(180) });
                        if hovered {
                            ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::ResizeHorizontal);
                        }
                        if resp.drag_started() && handle_hit.is_none() && resp.interact_pointer_pos().is_some_and(|p| handle.expand(3.0).contains(p)) {
                            self.editor_trim_drag = Some(i);
                            self.editor_selected_clip = Some(i);
                        }
                        if self.editor_trim_drag == Some(i) && resp.dragged() {
                            trim_delta = Some((i, resp.drag_delta().x / rect.width().max(1.0) * total));
                            ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
                        }
                        if resp.drag_stopped() && self.editor_trim_drag == Some(i) {
                            self.editor_trim_drag = None;
                            self.editor_trim_bounce = 1.0;
                        }
                        if resp.clicked()
                            && handle_hit.is_none()
                            && band_hit.is_none()
                            && let Some(p) = resp.interact_pointer_pos()
                            && r.contains(p)
                            && !handle.expand(3.0).contains(p) {
                            if self.editor_razor {
                                let mut np = ((p.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
                                if self.editor_snap {
                                    let mut marks = vec![0.0, 1.0, self.editor_playhead];
                                    for (start, len) in &spans {
                                        marks.push((start / seconds_total).clamp(0.0, 1.0));
                                        marks.push(((start + len) / seconds_total).clamp(0.0, 1.0));
                                    }
                                    marks.extend(self.editor_markers.iter().copied());
                                    np = crate::app::snap_playhead(np, &marks, 0.015);
                                }
                                let keep = if ui.input(|i| i.modifiers.shift) {
                                    crate::app::RazorKeep::Left
                                } else if ui.input(|i| i.modifiers.ctrl || i.modifiers.command) {
                                    crate::app::RazorKeep::Right
                                } else {
                                    crate::app::RazorKeep::Both
                                };
                                razor_hit = Some((np, keep));
                            } else {
                                clicked_clip = Some(i);
                            }
                        }
                        // Razor hover: the cut line follows the pointer over a clip.
                        if self.editor_razor
                            && handle_hit.is_none()
                            && let Some(hp) = resp.hover_pos()
                            && r.contains(hp) {
                            let cut = hp.x.clamp(r.left() + 2.0, r.right() - 2.0);
                            painter.line_segment([egui::pos2(cut, r.top()), egui::pos2(cut, r.bottom())], egui::Stroke::new(3.0, egui::Color32::from_black_alpha(200)));
                            painter.extend(egui::Shape::dashed_line(&[egui::pos2(cut, r.top()), egui::pos2(cut, r.bottom())], egui::Stroke::new(1.0, egui::Color32::WHITE), 4.0, 3.0));
                            ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::Crosshair);
                        }
                    }
                    if let Some((i, d)) = trim_delta
                        && let Some(c) = self.editor_timeline.get_mut(i) {
                        c.seconds = crate::app::trim_seconds(c.seconds, d);
                    }
                    if let Some((np, keep)) = razor_hit
                        && let Some((i, local)) = crate::app::clip_at(&self.editor_timeline, np, total)
                        && let Some(c) = self.editor_timeline.get(i).cloned()
                        && let Some((left, right)) = crate::app::razor_parts(c.seconds, local, keep) {
                        match (left, right) {
                            (Some(a), Some(b)) => {
                                self.editor_timeline[i].seconds = a;
                                self.editor_timeline.insert(i + 1, crate::app::EditorClip {
                                    name: format!("{}b", c.name),
                                    seconds: b,
                                    speed: c.speed,
                                    muted: c.muted,
                                    solo: c.solo,
                                    path: c.path.clone(),
                                });
                                self.editor_selected_clip = Some(i + 1);
                                // The fade after the old clip now follows its second half.
                                for t in &mut self.editor_transitions {
                                    if t.after >= i {
                                        t.after += 1;
                                    }
                                }
                                self.editor_crossfade_drag = None;
                            }
                            (Some(a), None) => {
                                self.editor_timeline[i].seconds = a;
                                self.editor_selected_clip = Some(i);
                            }
                            (None, Some(b)) => {
                                self.editor_timeline[i].seconds = b;
                                self.editor_timeline[i].name = format!("{}b", c.name);
                                self.editor_selected_clip = Some(i);
                            }
                            _ => {}
                        }
                        self.editor_select_pulse = 1.0;
                        self.editor_playhead_target = np;
                        self.editor_playhead_vel = 0.0;
                    }
                    if let Some(i) = clicked_clip {
                        self.editor_selected_clip = Some(i);
                        self.editor_select_pulse = 1.0;
                    }

                    // Text lane: one block per overlay on the shared time base, click to select.
                    painter.rect_filled(text_lane, 4.0, egui::Color32::from_rgb(26, 22, 14));
                    painter.text(
                        egui::pos2(text_lane.left() + 4.0, text_lane.center().y),
                        egui::Align2::LEFT_CENTER,
                        "T",
                        egui::FontId::monospace(9.0),
                        muted(),
                    );
                    for (i, r) in &text_rects {
                        let t = &self.editor_texts[*i];
                        let selected = self.editor_selected_text == Some(*i);
                        painter.rect_filled(*r, 4.0, amber().gamma_multiply(if selected { 0.55 } else { 0.26 }));
                        painter.rect_stroke(*r, 4.0, egui::Stroke::new(if selected { 2.0 } else { 1.0 }, amber()), egui::StrokeKind::Inside);
                        painter.with_clip_rect(*r).text(
                            r.left_top() + egui::vec2(5.0, 2.0),
                            egui::Align2::LEFT_TOP,
                            &t.text,
                            egui::FontId::proportional(10.0),
                            if selected { text() } else { muted() },
                        );
                    }
                    if text_hit.is_some() && resp.hovered() {
                        ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand);
                    }

                    // Crossfade bands: the overlap of two neighbouring clips, hatched with both
                    // clip colours blended, with a handle that drags the fade length and a click
                    // that opens the transition picker.
                    for (ti, band) in band_rects.iter().copied() {
                        let t = &self.editor_transitions[ti];
                        let max = crate::app::crossfade_max(&self.editor_timeline, t.after);
                        let d = t.seconds.clamp(0.0, max);
                        let ca = colors.get(t.after).copied().unwrap_or_else(accent);
                        let cb = colors.get(t.after + 1).copied().unwrap_or_else(green);
                        let mix = |a: u8, b: u8| ((a as u16 + b as u16) / 2) as u8;
                        let blend = egui::Color32::from_rgb(mix(ca.r(), cb.r()), mix(ca.g(), cb.g()), mix(ca.b(), cb.b()));
                        painter.rect_filled(band, 5.0, blend.gamma_multiply(0.5));
                        // Hatch so the band reads as an overlap, not a third clip.
                        let hatch = painter.with_clip_rect(band.shrink(1.0));
                        let mut hx = band.left() - band.height();
                        while hx < band.right() {
                            hatch.line_segment(
                                [egui::pos2(hx, band.bottom()), egui::pos2(hx + band.height(), band.top())],
                                egui::Stroke::new(1.0, egui::Color32::from_white_alpha(26)),
                            );
                            hx += 7.0;
                        }
                        painter.rect_stroke(band, 5.0, egui::Stroke::new(1.5, blend), egui::StrokeKind::Inside);

                        // The handle: a round knob with a double arrow at the centre of the band.
                        let active = self.editor_crossfade_drag.is_some_and(|(i, _)| i == ti);
                        let hovered = handle_hit == Some(ti);
                        let center = egui::pos2(band.center().x, (strip_top + strip_bottom) * 0.5);
                        let hc = if active { amber() } else if hovered { egui::Color32::WHITE } else { blend.gamma_multiply(1.6) };
                        painter.circle_filled(center, 8.0, egui::Color32::from_rgb(12, 14, 18));
                        painter.circle_stroke(center, 8.0, egui::Stroke::new(2.0, hc));
                        painter.line_segment([center + egui::vec2(-3.0, 0.0), center + egui::vec2(3.0, 0.0)], egui::Stroke::new(1.0, hc));
                        for side in [-1.0f32, 1.0] {
                            painter.line_segment([center + egui::vec2(side * 4.0, 0.0), center + egui::vec2(side * 1.8, -2.4)], egui::Stroke::new(1.5, hc));
                            painter.line_segment([center + egui::vec2(side * 4.0, 0.0), center + egui::vec2(side * 1.8, 2.4)], egui::Stroke::new(1.5, hc));
                        }
                        // The transition type on top and the seconds at the bottom, each clipped
                        // to the band so a narrow one truncates instead of spilling over a clip.
                        if band.width() > 28.0 {
                            let labels = painter.with_clip_rect(band.shrink(2.0));
                            labels.text(
                                egui::pos2(center.x, band.top() + 4.0),
                                egui::Align2::CENTER_TOP,
                                t.kind_name(),
                                egui::FontId::monospace(8.0),
                                hc,
                            );
                            labels.text(
                                egui::pos2(center.x, band.bottom() - 4.0),
                                egui::Align2::CENTER_BOTTOM,
                                format!("{d:.2}s"),
                                egui::FontId::monospace(9.0),
                                hc,
                            );
                        }
                        if hovered || active {
                            ui.output_mut(|o| o.cursor_icon = if active { egui::CursorIcon::Grabbing } else { egui::CursorIcon::ResizeHorizontal });
                        }
                    }
                    if let Some(ti) = band_hit
                        && handle_hit.is_none()
                        && let Some(t) = self.editor_transitions.get(ti)
                    {
                        let _ = resp.clone().on_hover_text(format!(
                            "{} · {:.2}s - click to change the transition",
                            t.kind_name(),
                            t.seconds
                        ));
                    }

                    // Dragging a handle: the spring chases the pointer, clamped to half of both clips.
                    if resp.drag_started()
                        && let Some(ti) = handle_hit
                        && let Some(t) = self.editor_transitions.get(ti).cloned()
                    {
                        self.editor_crossfade_drag = Some((ti, t.seconds));
                        if self.editor_crossfade_vel.len() <= ti {
                            self.editor_crossfade_vel.resize(ti + 1, 0.0);
                        }
                        self.editor_crossfade_vel[ti] = 0.0;
                    }
                    if let Some((ti, start)) = self.editor_crossfade_drag {
                        if resp.drag_stopped() {
                            self.editor_crossfade_drag = None;
                        } else if resp.dragged()
                            && let Some(t) = self.editor_transitions.get(ti).cloned()
                        {
                            let max = crate::app::crossfade_max(&self.editor_timeline, t.after);
                            // The band's right edge (the first clip's end) is fixed and it grows
                            // left, so its centre moves half as fast, the other way: invert that
                            // to keep the handle under the pointer.
                            let dx = resp.total_drag_delta().map(|d| -2.0 * d.x).unwrap_or(0.0);
                            let target = crate::app::crossfade_drag_seconds(start, dx, rect.width(), seconds_total, max, self.editor_fps, self.editor_snap);
                            let vel = self.editor_crossfade_vel.get(ti).copied().unwrap_or(0.0);
                            let (p, v) = crate::app::crossfade_handle_step(t.seconds, vel, target, max, dt);
                            self.editor_transitions[ti].seconds = p;
                            if let Some(slot) = self.editor_crossfade_vel.get_mut(ti) {
                                *slot = v;
                            }
                            ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
                        }
                    }

                    // A band click (not the handle) opens the transition picker with the catalog.
                    if resp.clicked()
                        && handle_hit.is_none()
                        && let Some(ti) = band_hit
                    {
                        let pos = band_rects.iter().find(|(i, _)| *i == ti).map(|(_, r)| r.center()).unwrap_or_default();
                        self.editor_transition_menu = crate::app::toggle_transition_menu(self.editor_transition_menu, ti, pos);
                    }
                    if let Some((ti, pos)) = self.editor_transition_menu {
                        let mut close = false;
                        let shown = egui::Popup::from_response(&resp)
                            .id(egui::Id::unique("editor_transition_kind"))
                            .open(true)
                            .at_position(pos)
                            .show(|ui| {
                                ui.set_min_width(170.0);
                                ui.label(RichText::new("Transition").small().strong().color(muted()));
                                let current = self.editor_transitions.get(ti).map(|t| t.xfade()).unwrap_or_default();
                                for kind in local_llm_media::xfade::Transition::ALL {
                                    if ui.selectable_label(kind == current, kind.name()).clicked() {
                                        if let Some(t) = self.editor_transitions.get_mut(ti) {
                                            t.kind = kind.name().to_string();
                                        }
                                        close = true;
                                    }
                                }
                            });
                        if let Some(shown) = shown {
                            let pointer = ui.input(|i| i.pointer.interact_pos());
                            let outside = ui.input(|i| i.pointer.any_click())
                                && pointer.is_some_and(|p| !shown.response.rect.contains(p));
                            if outside || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                                close = true;
                            }
                        } else if ui.input(|i| i.pointer.any_click()) {
                            close = true;
                        }
                        if close {
                            self.editor_transition_menu = None;
                        }
                    }

                    // Markers.
                    if self.editor_marker_bounce > 0.0 {
                        self.editor_marker_bounce = (self.editor_marker_bounce - dt * 3.0).max(0.0);
                    }
                    for m in &self.editor_markers {
                        let mx = rect.left() + rect.width() * (*m).clamp(0.0, 1.0);
                        let bounce = self.editor_marker_bounce * 3.0;
                        painter.line_segment([egui::pos2(mx, rect.top() + 16.0), egui::pos2(mx, rect.bottom())], egui::Stroke::new(1.0, egui::Color32::from_rgb(120, 200, 255).gamma_multiply(0.5)));
                        let top = egui::pos2(mx, rect.top() + 14.0 - bounce);
                        painter.add(egui::Shape::convex_polygon(vec![top, egui::pos2(mx - 5.0, top.y + 6.0), egui::pos2(mx, top.y + 12.0), egui::pos2(mx + 5.0, top.y + 6.0)], egui::Color32::from_rgb(120, 200, 255), egui::Stroke::NONE));
                    }

                    // Playhead with a little wobble while it moves.
                    let x = rect.left() + rect.width() * self.editor_playhead;
                    let wobble = (self.editor_playhead_vel.abs() * 1.5).min(3.0);
                    if self.editor_snap_flash > 0.0 {
                        painter.circle_stroke(egui::pos2(x, rect.top() + 8.0), 12.0 + (1.0 - self.editor_snap_flash) * 10.0, egui::Stroke::new(2.0, green().gamma_multiply(self.editor_snap_flash * 0.7)));
                        self.editor_snap_flash = (self.editor_snap_flash - dt * 3.5).max(0.0);
                    }
                    painter.line_segment([egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())], egui::Stroke::new(2.0, amber()));
                    painter.circle_filled(egui::pos2(x, rect.top() + 8.0), 5.0 + wobble, amber());
                    painter.circle_stroke(egui::pos2(x, rect.top() + 8.0), 8.0 + wobble, egui::Stroke::new(1.0, amber().gamma_multiply(0.35)));
                    if (self.editor_playhead - self.editor_playhead_target).abs() > 0.0005 || self.editor_playing || resp.dragged() || self.editor_trim_drag.is_some() {
                        ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
                    }
                });

            ui.add_space(6.0);
            // Minimap: whole sequence at a glance, click to jump.
            let (mm, mm_resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 16.0), egui::Sense::click());
            let mp = ui.painter_at(mm);
            mp.rect_filled(mm, 4.0, egui::Color32::from_rgb(14, 16, 20));
            for (i, (start, len)) in spans.iter().enumerate() {
                let x = mm.left() + mm.width() * start / total;
                let w = mm.width() * len / total;
                let r = egui::Rect::from_min_size(egui::pos2(x + 1.0, mm.top() + 2.0), egui::vec2((w - 2.0).max(2.0), mm.height() - 4.0));
                let c = if i % 2 == 0 { accent() } else { green() };
                mp.rect_filled(r, 2.0, c.gamma_multiply(if self.editor_selected_clip == Some(i) { 0.9 } else { 0.45 }));
            }
            for t in &self.editor_transitions {
                if let Some((start, _)) = spans.get(t.after) {
                    let x = mm.left() + mm.width() * start / total;
                    mp.line_segment([egui::pos2(x, mm.top()), egui::pos2(x, mm.bottom())], egui::Stroke::new(1.0, egui::Color32::from_white_alpha(160)));
                }
            }
            if self.editor_loop_enabled {
                let x1 = mm.left() + mm.width() * self.editor_loop_in;
                let x2 = mm.left() + mm.width() * self.editor_loop_out;
                mp.rect_stroke(egui::Rect::from_min_max(egui::pos2(x1, mm.top()), egui::pos2(x2, mm.bottom())), 2.0, egui::Stroke::new(1.0, accent()), egui::StrokeKind::Inside);
            }
            let px = mm.left() + mm.width() * self.editor_playhead;
            mp.line_segment([egui::pos2(px, mm.top()), egui::pos2(px, mm.bottom())], egui::Stroke::new(1.5, amber()));
            if mm_resp.clicked()
                && let Some(p) = mm_resp.interact_pointer_pos() {
                self.editor_playhead_target = ((p.x - mm.left()) / mm.width()).clamp(0.0, 1.0);
                self.editor_playing = false;
            }

            ui.add_space(6.0);
            // Clip strip: select, nudge duration, reorder, remove.
            egui::ScrollArea::horizontal()
                .id_salt("clip_strip")
                .max_height(34.0)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Clips").small().color(muted()));
                        let mut remove = None;
                        let mut up = None;
                        let mut down = None;
                        for (i, clip) in self.editor_timeline.iter_mut().enumerate() {
                            let selected = self.editor_selected_clip == Some(i);
                            ui.group(|ui| {
                                if ui.selectable_label(selected, format!("{} {}", i + 1, clip.name)).clicked() {
                                    self.editor_selected_clip = Some(i);
                                }
                                if ui.small_button("−").clicked() {
                                    clip.seconds = crate::app::clamp_clip_seconds(clip.seconds - 0.5);
                                }
                                ui.label(RichText::new(format!("{:.1}s", clip.seconds)).small());
                                if ui.small_button("+").clicked() {
                                    clip.seconds = crate::app::clamp_clip_seconds(clip.seconds + 0.5);
                                }
                                if ui.small_button("◀").clicked() && i > 0 {
                                    up = Some(i);
                                }
                                if ui.small_button("▶").clicked() {
                                    down = Some(i);
                                }
                                if ui.small_button("x").clicked() {
                                    remove = Some(i);
                                }
                            });
                        }
                        if let Some(i) = up {
                            self.editor_timeline.swap(i, i - 1);
                            self.editor_selected_clip = Some(i - 1);
                        }
                        if let Some(i) = down
                            && i + 1 < self.editor_timeline.len() {
                            self.editor_timeline.swap(i, i + 1);
                            self.editor_selected_clip = Some(i + 1);
                        }
                        if let Some(i) = remove {
                            self.editor_timeline.remove(i);
                            self.forget_clip_fades(i);
                            if self.editor_selected_clip == Some(i) {
                                self.editor_selected_clip = None;
                            }
                        }
                    });
                });
        });
    }
}

/// The render card's bar: the real fraction when the tool reports one, otherwise a soft
/// indeterminate pulse so a running render never looks stalled.
fn render_progress(ui: &mut egui::Ui, fraction: Option<f32>) {
    if let Some(f) = fraction {
        ui.add(egui::ProgressBar::new(f.clamp(0.0, 1.0)).desired_height(6.0));
        return;
    }
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 6.0), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 3.0, ui.visuals().extreme_bg_color);
    let t = ui.input(|i| i.time) as f32;
    let span = rect.width() * 0.28;
    let x = (t * 0.7).sin() * 0.5 + 0.5;
    let left = rect.left() + (rect.width() - span) * x;
    let seg = egui::Rect::from_min_size(egui::pos2(left, rect.top()), egui::vec2(span, rect.height()));
    p.rect_filled(seg, 3.0, accent().gamma_multiply(0.85));
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
}

/// Label of a text animation in the picker.
fn anim_name(anim: local_llm_media::text::TextAnim) -> &'static str {
    use local_llm_media::text::TextAnim;
    match anim {
        TextAnim::Fade => "Fade",
        TextAnim::SlideLeft => "Slide in",
        TextAnim::Typewriter => "Typewriter",
    }
}

/// The colour a text overlay draws with: a CSS-ish name (`white`, `yellow`, ...) or `#rrggbb`.
fn text_color(name: &str) -> egui::Color32 {
    let name = name.trim().to_lowercase();
    if let Some(hex) = name.strip_prefix('#')
        && let Ok(v) = u32::from_str_radix(hex, 16)
        && hex.len() == 6
    {
        return egui::Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8);
    }
    match name.as_str() {
        "black" => egui::Color32::BLACK,
        "red" => egui::Color32::from_rgb(255, 90, 90),
        "yellow" => egui::Color32::from_rgb(255, 220, 80),
        "green" => egui::Color32::from_rgb(120, 220, 120),
        "blue" => egui::Color32::from_rgb(110, 160, 255),
        "orange" => egui::Color32::from_rgb(255, 170, 70),
        _ => egui::Color32::WHITE,
    }
}

fn format_timecode(seconds: f32) -> String {
    let s = seconds.max(0.0) as u32;
    let m = s / 60;
    let sec = s % 60;
    let ms = ((seconds.max(0.0) - s as f32) * 10.0) as u32;
    format!("{m:02}:{sec:02}.{ms}")
}

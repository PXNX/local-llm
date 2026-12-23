//! Interactive tutorials: a coach-mark overlay that points at the real UI.
//!
//! Every tutorial is a list of steps. A step highlights one target - a sidebar row or a region
//! the open page recorded while laying out - and explains it. Sidebar steps are interactive:
//! clicking the highlighted row also moves on. Any tutorial can be left at any time (Skip or
//! Esc) and is replayed from the Tutorials page.

use eframe::egui::{self, Color32, Pos2, Rect, RichText, Stroke, StrokeKind, Vec2};

use super::App;
use crate::config::Page;
use crate::icons;
use crate::theme::{accent, faint, green, muted, surface_high, text};
use crate::ui;

/// A page region a tutorial can point at. Pages record these while they lay out.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Area {
    Monitor,
    Timeline,
    TextLane,
    Crossfade,
    MediaBin,
    Inspector,
}

/// What a step highlights.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    /// One row of the sidebar.
    Nav(Page),
    /// A region recorded by the page that is open.
    Area(Area),
    /// Nothing specific: the content area of the open page.
    Page,
}

pub struct TutorialStep {
    pub title: &'static str,
    pub body: &'static str,
    pub target: Target,
    /// The page the step is about. Area steps open it so the region exists; nav steps only
    /// point at the sidebar row.
    pub action: Option<Page>,
}

pub struct Tutorial {
    pub id: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub steps: &'static [TutorialStep],
}

pub const TUTORIALS: &[Tutorial] = &[
    Tutorial {
        id: "basics",
        title: "Getting around",
        summary: "The sidebar, the dashboard and where everything else lives.",
        steps: &[
            TutorialStep {
                title: "Welcome",
                body: "local-llm is one window for the whole studio: workflows, models, servers and a video editor. This tutorial points at the real UI - press Next, or click the highlighted item.",
                target: Target::Page,
                action: None,
            },
            TutorialStep {
                title: "Home",
                body: "Home is the dashboard: what needs attention, the flows you use most and the state of the local servers.",
                target: Target::Nav(Page::Home),
                action: Some(Page::Home),
            },
            TutorialStep {
                title: "Studio",
                body: "Studio lists every workflow by category. Search it, or tick Show advanced tools to see everything.",
                target: Target::Nav(Page::Studio),
                action: Some(Page::Studio),
            },
            TutorialStep {
                title: "Video editor",
                body: "The editor imports media, cuts on a timeline with typed crossfades and text overlays, and renders real mp4 files.",
                target: Target::Nav(Page::EditorSuite),
                action: Some(Page::EditorSuite),
            },
            TutorialStep {
                title: "Models",
                body: "Models keeps every model file in one folder: downloads, storage, duplicates and the server processes using them.",
                target: Target::Nav(Page::Models),
                action: Some(Page::Models),
            },
            TutorialStep {
                title: "Docs and settings",
                body: "Docs / Guides holds the architecture and a page per tool; Preferences / Setup has the settings, workspaces and keys.",
                target: Target::Nav(Page::Docs),
                action: Some(Page::Docs),
            },
            TutorialStep {
                title: "That's the tour",
                body: "Tutorials live here - start, replay or skip any of them. Esc always leaves one, and nothing is locked while it runs.",
                target: Target::Nav(Page::Tour),
                action: Some(Page::Tour),
            },
        ],
    },
    Tutorial {
        id: "editor",
        title: "Editing a video",
        summary: "The monitor, timeline, crossfades, text lane and inspector.",
        steps: &[
            TutorialStep {
                title: "Program monitor",
                body: "The monitor previews the frame under the playhead. Space plays, Home/End jump, and the transport under it scrubs.",
                target: Target::Area(Area::Monitor),
                action: Some(Page::EditorSuite),
            },
            TutorialStep {
                title: "Timeline",
                body: "Clips share one time base. Drag to scrub, S splits at the playhead, M drops a marker, and the arrow keys nudge by one frame (Shift: five).",
                target: Target::Area(Area::Timeline),
                action: Some(Page::EditorSuite),
            },
            TutorialStep {
                title: "Crossfades",
                body: "A fade blends two neighbouring clips. Drag its handle to change the length, or click the band to pick a transition kind from the catalog.",
                target: Target::Area(Area::Crossfade),
                action: Some(Page::EditorSuite),
            },
            TutorialStep {
                title: "Text lane",
                body: "The lane under the clips holds text overlays. + Text adds one at the playhead; select it to edit its words, size, colour and animation in the inspector.",
                target: Target::Area(Area::TextLane),
                action: Some(Page::EditorSuite),
            },
            TutorialStep {
                title: "Media bin and inspector",
                body: "The bin holds imported assets; the inspector edits the selected clip, crossfade or text overlay. Export renders the whole timeline.",
                target: Target::Area(Area::Inspector),
                action: Some(Page::EditorSuite),
            },
            TutorialStep {
                title: "That's the editor",
                body: "The editor guide under Docs / Guides covers every tool in the timeline and the media workflows in more detail.",
                target: Target::Page,
                action: Some(Page::EditorSuite),
            },
        ],
    },
    Tutorial {
        id: "models",
        title: "Models and local AI",
        summary: "One models folder, the coding page and the settings that drive them.",
        steps: &[
            TutorialStep {
                title: "Models",
                body: "Every model file lives in one folder - downloads, storage and the servers that use them, all on this page.",
                target: Target::Nav(Page::Models),
                action: Some(Page::Models),
            },
            TutorialStep {
                title: "Coding / LLM",
                body: "Coding / LLM picks the local coding model, tunes the context for this machine and opens the editors.",
                target: Target::Nav(Page::Coding),
                action: Some(Page::Coding),
            },
            TutorialStep {
                title: "Preferences",
                body: "Preferences keeps the general settings, workspaces, API keys and MCP servers. Each workspace also has its own settings file.",
                target: Target::Nav(Page::Preferences),
                action: Some(Page::Preferences),
            },
            TutorialStep {
                title: "Done",
                body: "Replay any tutorial from this page whenever you want - the progress is remembered per tutorial.",
                target: Target::Nav(Page::Tour),
                action: Some(Page::Tour),
            },
        ],
    },
];

/// The running tutorial and its animated spotlight.
#[derive(Clone, Copy)]
pub struct TutorialRun {
    pub tutorial: usize,
    pub step: usize,
    /// The spotlight rectangle, springing towards the step's target.
    spot: Rect,
    vel: [f32; 4],
}

impl TutorialRun {
    pub fn new(tutorial: usize) -> Self {
        Self { tutorial, step: 0, spot: Rect::from_min_size(Pos2::ZERO, Vec2::ZERO), vel: [0.0; 4] }
    }
}

/// The step after `step`, stopping at the last one.
pub fn next_step(step: usize, len: usize) -> usize {
    (step + 1).min(len.saturating_sub(1))
}

/// The step before `step`, stopping at the first one.
pub fn prev_step(step: usize) -> usize {
    step.saturating_sub(1)
}

/// A first run starts the basics tutorial once, from Home. Old configs only know `tour_done`.
pub fn first_run_tutorial(tour_done: bool, tutorials_done: &[String], page: Page) -> Option<usize> {
    (!tour_done && tutorials_done.is_empty() && page == Page::Home).then_some(0)
}

/// Capture hook: `LOCAL_LLM_TUTORIAL_DEMO=<id|index>` and `LOCAL_LLM_TUTORIAL_STEP=<n>`.
pub fn demo_tutorial() -> Option<(usize, usize)> {
    let value = std::env::var("LOCAL_LLM_TUTORIAL_DEMO").ok()?;
    let index = TUTORIALS.iter().position(|t| t.id == value).or_else(|| value.parse().ok())?;
    let step = std::env::var("LOCAL_LLM_TUTORIAL_STEP").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    Some((index, step))
}

/// The four rectangles that dim everything except `spot`, in screen coordinates.
pub fn dim_rects(spot: Rect, screen: Rect) -> [Rect; 4] {
    let s = spot.intersect(screen);
    [
        Rect::from_min_max(screen.min, egui::pos2(screen.right(), s.top())),
        Rect::from_min_max(egui::pos2(screen.left(), s.bottom()), screen.max),
        Rect::from_min_max(egui::pos2(screen.left(), s.top()), egui::pos2(s.left(), s.bottom())),
        Rect::from_min_max(egui::pos2(s.right(), s.top()), egui::pos2(screen.right(), s.bottom())),
    ]
}

/// The content pane: right of the sidebar and below the top bar.
pub fn content_rect(screen: Rect, nav_right: Option<f32>) -> Rect {
    let left = nav_right.map(|r| r + 24.0).unwrap_or(screen.left() + 260.0);
    let max = Pos2::new((screen.right() - 24.0).max(screen.left()), (screen.bottom() - 24.0).max(screen.top()));
    let min = Pos2::new(left.clamp(screen.left(), max.x), (screen.top() + 64.0).clamp(screen.top(), max.y));
    Rect::from_min_max(min, max)
}

/// A target rectangle grown a little and kept on screen.
pub fn spotlight(target: Rect, screen: Rect) -> Rect {
    target.expand(6.0).intersect(screen)
}

/// Where the tooltip card goes so it never covers the spotlight if there is room.
pub fn card_pos(spot: Rect, screen: Rect, card: Vec2) -> Pos2 {
    let gap = 14.0;
    let pad = 10.0;
    let clamp_x = |x: f32| x.clamp(screen.left() + pad, (screen.right() - card.x - pad).max(screen.left() + pad));
    let clamp_y = |y: f32| y.clamp(screen.top() + pad, (screen.bottom() - card.y - pad).max(screen.top() + pad));
    let side = spot.width() < 320.0 && spot.right() + gap + card.x <= screen.right() - pad;
    let x = if side { spot.right() + gap } else { clamp_x(spot.center().x - card.x * 0.5) };
    let below = spot.bottom() + gap;
    let above = spot.top() - gap - card.y;
    let y = if side {
        clamp_y(spot.center().y - card.y * 0.35)
    } else if below + card.y <= screen.bottom() - pad {
        below
    } else if above >= screen.top() + pad {
        above
    } else {
        clamp_y(screen.center().y - card.y * 0.5)
    };
    Pos2::new(clamp_x(x), clamp_y(y))
}

/// One step of a slightly under-damped spring for the spotlight rectangle, so it glides (and
/// overshoots a touch) from one target to the next.
pub fn spring_rect(current: Rect, target: Rect, vel: &mut [f32; 4], dt: f32) -> Rect {
    const STIFFNESS: f32 = 220.0;
    const DAMPING: f32 = 26.0;
    let dt = dt.clamp(1.0 / 240.0, 1.0 / 30.0);
    let mut c = [current.min.x, current.min.y, current.width(), current.height()];
    let t = [target.min.x, target.min.y, target.width(), target.height()];
    for ((c, target), v) in c.iter_mut().zip(t).zip(vel.iter_mut()) {
        let a = (target - *c) * STIFFNESS - *v * DAMPING;
        *v += a * dt;
        *c += *v * dt;
    }
    Rect::from_min_size(Pos2::new(c[0], c[1]), Vec2::new(c[2].max(0.0), c[3].max(0.0)))
}

impl App {
    pub fn start_tutorial(&mut self, index: usize) {
        self.start_tutorial_at(index, 0);
    }

    pub fn start_tutorial_at(&mut self, index: usize, step: usize) {
        let Some(tutorial) = TUTORIALS.get(index) else { return };
        let step = step.min(tutorial.steps.len().saturating_sub(1));
        let mut run = TutorialRun::new(index);
        run.step = step;
        self.tutorial = Some(run);
        // An area only exists on its page: open it so the spotlight has something to point at.
        if matches!(tutorial.steps[step].target, Target::Area(_))
            && let Some(page) = tutorial.steps[step].action
        {
            self.select(page);
        }
    }

    /// The running tutorial's id and step, for tests and the status line.
    pub fn tutorial_running(&self) -> Option<(&'static str, usize)> {
        self.tutorial.map(|r| (TUTORIALS[r.tutorial].id, r.step))
    }

    pub fn tutorial_done(&self, id: &str) -> bool {
        self.cfg.tutorials_done.iter().any(|t| t == id) || (id == "basics" && self.cfg.tour_done)
    }

    pub fn skip_tutorial(&mut self) {
        self.finish_tutorial();
    }

    fn finish_tutorial(&mut self) {
        let Some(run) = self.tutorial.take() else { return };
        let id = TUTORIALS[run.tutorial].id;
        if !self.cfg.tutorials_done.iter().any(|t| t == id) {
            self.cfg.tutorials_done.push(id.to_string());
        }
        // Keep the old flag in sync: older builds only know tour_done.
        if id == "basics" {
            self.cfg.tour_done = true;
        }
        self.save_config();
    }

    /// The rect a target resolves to this frame, with a content-area fallback.
    fn tutorial_target(&self, target: Target, screen: Rect) -> Rect {
        let rect = match target {
            Target::Nav(page) => self.nav_rects.get(&page).copied(),
            Target::Area(area) => self.tutorial_rects.get(&area).copied(),
            Target::Page => None,
        };
        let nav_right = self.nav_rects.get(&self.cfg.page).map(|r| r.right());
        spotlight(rect.unwrap_or_else(|| content_rect(screen, nav_right)), screen)
    }

    /// The Tutorials page: every tutorial with its progress and a Start / Replay button.
    pub(super) fn tutorial_page(&mut self, ui: &mut egui::Ui) {
        ui::page_header(ui, icons::HELP_CIRCLE_OUTLINE, "Tutorials", "Short interactive tours of the real UI - start any, skip any time.");
        ui.add_space(8.0);
        ui::card(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui::icon(ui, icons::INFORMATION_OUTLINE, accent());
                ui.label(RichText::new("A tutorial dims the window and points at the real control. Nothing is locked: keep working, click the highlighted sidebar item to move on, or press Next.").small().color(muted()));
            });
        });
        ui.add_space(10.0);
        let mut start = None;
        for (i, tutorial) in TUTORIALS.iter().enumerate() {
            let done = self.tutorial_done(tutorial.id);
            ui::card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(tutorial.title).size(16.0).strong());
                            if done {
                                ui.label(RichText::new("DONE").small().strong().color(green()));
                            }
                        });
                        ui.label(RichText::new(tutorial.summary).small().color(muted()));
                        let minutes = ((tutorial.steps.len() as f32 * 8.0) / 60.0).ceil().max(1.0) as u32;
                        ui.label(RichText::new(format!("{} steps · about {minutes} min", tutorial.steps.len())).small().color(faint()));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let icon = if done { icons::REFRESH } else { icons::PLAY };
                        if ui::button(ui, icon, if done { "Replay" } else { "Start" }).clicked() {
                            start = Some(i);
                        }
                    });
                });
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    for (n, step) in tutorial.steps.iter().enumerate() {
                        ui.label(RichText::new(format!("{}. {}", n + 1, step.title)).small().color(faint()))
                            .on_hover_text(step.body);
                    }
                });
            });
            ui.add_space(8.0);
        }
        if let Some(i) = start {
            self.start_tutorial(i);
        }
    }

    /// The coach-mark overlay, drawn over the page (and under dialogs) while a tutorial runs.
    pub(super) fn tutorial_overlay(&mut self, ctx: &egui::Context) {
        let Some(mut run) = self.tutorial else { return };
        let Some(tutorial) = TUTORIALS.get(run.tutorial) else {
            self.tutorial = None;
            return;
        };
        run.step = run.step.min(tutorial.steps.len().saturating_sub(1));
        let step = &tutorial.steps[run.step];
        let screen = ctx.content_rect();
        let target = self.tutorial_target(step.target, screen);
        run.spot = if run.spot.width() < 1.0 && run.spot.height() < 1.0 {
            target
        } else {
            spring_rect(run.spot, target, &mut run.vel, ctx.input(|i| i.stable_dt))
        };
        let spot = run.spot;

        let (esc, enter) = ctx.input(|i| (i.key_pressed(egui::Key::Escape), i.key_pressed(egui::Key::Enter)));
        let clicked = ctx.input(|i| i.pointer.primary_clicked().then(|| i.pointer.interact_pos()).flatten());
        let click_target = clicked.is_some_and(|p| spot.expand(2.0).contains(p)) && matches!(step.target, Target::Nav(_));

        let time = ctx.input(|i| i.time) as f32;
        let pulse = 0.5 + 0.5 * (time * 2.4).sin();
        let dark = self.cfg.dark;
        let dim = if dark { Color32::from_black_alpha(175) } else { Color32::from_black_alpha(105) };
        egui::Area::new(egui::Id::unique("tutorial_dim"))
            .order(egui::Order::Foreground)
            .fade_in(false)
            .interactable(false)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                ui.set_min_size(screen.size());
                let painter = ui.painter();
                for rect in dim_rects(spot, screen) {
                    painter.rect_filled(rect, 0.0, dim);
                }
                let glow = accent().gamma_multiply(0.20 + 0.18 * pulse);
                painter.rect(spot.expand(3.0), 12.0, Color32::TRANSPARENT, Stroke::new(6.0, glow), StrokeKind::Outside);
                painter.rect_stroke(spot, 10.0, Stroke::new(2.0, accent()), StrokeKind::Outside);
            });

        let mut next = enter;
        let mut back = false;
        let mut finish = esc;
        let card = Vec2::new(368.0, 230.0);
        let pos = card_pos(spot, screen, card);
        let last = run.step + 1 >= tutorial.steps.len();
        egui::Area::new(egui::Id::unique("tutorial_card"))
            .order(egui::Order::Tooltip)
            .fade_in(false)
            .fixed_pos(pos)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(surface_high())
                    .stroke(Stroke::new(1.0, accent().gamma_multiply(0.6)))
                    .corner_radius(12)
                    .inner_margin(14)
                    .shadow(egui::epaint::Shadow { offset: [0, 6], blur: 18, spread: 0, color: Color32::from_black_alpha(120) })
                    .show(ui, |ui| {
                        ui.set_width(340.0);
                        ui.horizontal(|ui| {
                            ui::icon(ui, icons::HELP_CIRCLE_OUTLINE, accent());
                            ui.label(RichText::new(format!("{} · STEP {} OF {}", tutorial.title.to_uppercase(), run.step + 1, tutorial.steps.len())).small().strong().color(muted()));
                        });
                        ui.add_space(6.0);
                        ui.label(RichText::new(step.title).size(18.0).strong().color(text()));
                        ui.add_space(3.0);
                        ui.label(RichText::new(step.body).size(13.0).color(text()));
                        if matches!(step.target, Target::Nav(_)) {
                            ui.add_space(6.0);
                            ui.label(RichText::new("Click the highlighted item - or press Next.").small().color(accent()));
                        }
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            for i in 0..tutorial.steps.len() {
                                let size = if i == run.step { 10.0 } else { 7.0 };
                                let (r, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
                                let c = if i <= run.step { accent() } else { faint() };
                                ui.painter().circle_filled(r.center(), size * 0.5, c);
                            }
                        });
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if run.step > 0 && ui.small_button("Back").clicked() {
                                back = true;
                            }
                            let icon = if last { icons::CHECK_CIRCLE } else { icons::ARROW_DOWN };
                            if ui::button(ui, icon, if last { "Finish" } else { "Next" }).clicked() {
                                next = true;
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("Skip").on_hover_text("Esc").clicked() {
                                    finish = true;
                                }
                            });
                        });
                        ui.add_space(2.0);
                        ui.label(RichText::new("Esc skips · Enter continues").small().color(faint()));
                    });
            });
        ctx.request_repaint_after(std::time::Duration::from_millis(16));

        if finish {
            self.finish_tutorial();
            return;
        }
        if next {
            if last {
                self.finish_tutorial();
                return;
            }
            run.step = next_step(run.step, tutorial.steps.len());
            if matches!(tutorial.steps[run.step].target, Target::Area(_))
                && let Some(page) = tutorial.steps[run.step].action
            {
                self.select(page);
            }
        } else if back {
            run.step = prev_step(run.step);
            if matches!(tutorial.steps[run.step].target, Target::Area(_))
                && let Some(page) = tutorial.steps[run.step].action
            {
                self.select(page);
            }
        } else if click_target {
            if last {
                self.finish_tutorial();
                return;
            }
            run.step = next_step(run.step, tutorial.steps.len());
        }
        self.tutorial = Some(run);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tutorial_is_well_formed() {
        assert!(!TUTORIALS.is_empty());
        let mut ids = std::collections::HashSet::new();
        for tutorial in TUTORIALS {
            assert!(ids.insert(tutorial.id), "duplicate tutorial id {}", tutorial.id);
            assert!(!tutorial.title.is_empty() && !tutorial.summary.is_empty());
            assert!(!tutorial.steps.is_empty(), "{} has no steps", tutorial.id);
            for step in tutorial.steps {
                assert!(!step.title.is_empty() && !step.body.is_empty());
                if matches!(step.target, Target::Area(_)) {
                    assert!(step.action.is_some(), "area step {:?} needs a page to open", step.title);
                }
            }
        }
    }

    #[test]
    fn step_navigation_stays_in_range() {
        assert_eq!(next_step(0, 4), 1);
        assert_eq!(next_step(3, 4), 3);
        assert_eq!(next_step(0, 0), 0);
        assert_eq!(prev_step(0), 0);
        assert_eq!(prev_step(2), 1);
    }

    #[test]
    fn a_first_run_starts_the_basics_tutorial_from_home() {
        assert_eq!(first_run_tutorial(false, &[], Page::Home), Some(0));
        assert_eq!(first_run_tutorial(true, &[], Page::Home), None, "already seen");
        assert_eq!(first_run_tutorial(false, &["basics".to_string()], Page::Home), None);
        assert_eq!(first_run_tutorial(false, &[], Page::EditorSuite), None, "not while working elsewhere");
    }

    #[test]
    fn the_spotlight_spring_converges_and_never_goes_negative() {
        let mut vel = [0.0; 4];
        let mut rect = Rect::from_min_size(egui::pos2(0.0, 0.0), Vec2::new(10.0, 10.0));
        let target = Rect::from_min_size(egui::pos2(100.0, 50.0), Vec2::new(200.0, 30.0));
        let mut previous = f32::INFINITY;
        for _ in 0..240 {
            rect = spring_rect(rect, target, &mut vel, 1.0 / 60.0);
            assert!(rect.width() >= 0.0 && rect.height() >= 0.0);
            assert!(rect.min.x.is_finite() && rect.min.y.is_finite());
            let distance = (rect.min - target.min).length() + (rect.size() - target.size()).length();
            assert!(distance <= previous + 1e-3, "the spring settles instead of oscillating forever: {distance} > {previous}");
            previous = distance.min(previous);
        }
        assert!((rect.min.x - target.min.x).abs() < 0.5, "{rect:?}");
        assert!((rect.min.y - target.min.y).abs() < 0.5, "{rect:?}");
        assert!((rect.width() - target.width()).abs() < 0.5, "{rect:?}");
        assert!((rect.height() - target.height()).abs() < 0.5, "{rect:?}");
    }

    #[test]
    fn the_spotlight_and_card_stay_on_screen() {
        let screen = Rect::from_min_size(egui::pos2(0.0, 0.0), Vec2::new(1200.0, 800.0));
        let nav = Rect::from_min_size(egui::pos2(10.0, 100.0), Vec2::new(210.0, 30.0));
        let spot = spotlight(nav, screen);
        assert!(screen.contains_rect(spot));
        let card = Vec2::new(368.0, 230.0);
        let pos = card_pos(spot, screen, card);
        assert!(pos.x >= screen.left() && pos.x + card.x <= screen.right(), "{pos:?}");
        assert!(pos.y >= screen.top() && pos.y + card.y <= screen.bottom(), "{pos:?}");
        // A band at the bottom gets its card above it.
        let band = Rect::from_min_max(egui::pos2(300.0, 600.0), egui::pos2(900.0, 780.0));
        let pos = card_pos(spotlight(band, screen), screen, card);
        assert!(pos.y + card.y <= 600.0, "{pos:?}");
        // The dim rectangles cover the screen around the spotlight exactly once.
        let rects = dim_rects(spot, screen);
        let covered: f32 = rects.iter().map(|r| r.width() * r.height()).sum();
        assert!((covered - (screen.width() * screen.height() - spot.width() * spot.height())).abs() < 1.0);
        for r in rects {
            assert!(screen.contains_rect(r));
            assert!(r.intersect(spot).area() < 0.01);
        }
    }

    #[test]
    fn the_content_fallback_stays_inside_tiny_screens() {
        let screen = Rect::from_min_size(egui::pos2(0.0, 0.0), Vec2::new(200.0, 120.0));
        let r = content_rect(screen, None);
        assert!(screen.contains_rect(r));
        assert!(r.width() >= 0.0 && r.height() >= 0.0);
    }
}

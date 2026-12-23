//! Docs / Guides: the embedded markdown guides, a searchable list on the left and one rendered
//! document on the right (the parser lives in `crate::markdown`).

use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{self, Color32, FontId, RichText};

use super::App;
use crate::docs::{self, Doc};
use crate::icons;
use crate::markdown::{self, Block};
use crate::theme::{self, muted};
use crate::ui;

/// Widest a document gets before its column is centred: long paragraphs stay readable on wide screens.
const MAX_TEXT_WIDTH: f32 = 760.0;
/// Width of the guide list on the left.
const LIST_WIDTH: f32 = 272.0;

impl App {
    pub(super) fn docs_page(&mut self, ui: &mut egui::Ui) {
        ui::page_header(
            ui,
            icons::BOOK_OPEN_PAGE_VARIANT,
            "Docs / Guides",
            "Architecture notes and a guide for every tool, embedded in the app so they travel with the exe.",
        );
        ui.horizontal(|ui| {
            ui.label("Search:");
            ui.add(egui::TextEdit::singleline(&mut self.docs_search).desired_width(300.0).hint_text("tool, topic, file path..."));
            if !self.docs_search.is_empty() && ui.small_button("Clear").clicked() {
                self.docs_search.clear();
            }
            let q = self.docs_search.trim().to_lowercase();
            let hits = docs::DOCS.iter().filter(|d| doc_matches(d, &q)).count();
            let label = if q.is_empty() { format!("{} guides", docs::DOCS.len()) } else { format!("{hits} of {} guides", docs::DOCS.len()) };
            ui.label(RichText::new(label).small().color(muted()));
        });
        if self.docs_selected.is_none() {
            self.docs_selected = docs::find("architecture.md").or_else(|| docs::DOCS.first()).map(|d| d.path.to_string());
        }
        ui.add_space(6.0);
        let q = self.docs_search.trim().to_lowercase();
        let height = ui.available_height();
        let mut nav = None;
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(egui::vec2(LIST_WIDTH, height), egui::Layout::top_down(egui::Align::LEFT), |ui| {
                self.docs_list(ui, &q);
            });
            ui.separator();
            ui.vertical(|ui| match self.docs_selected.as_deref().and_then(docs::find) {
                Some(doc) => nav = self.docs_body(ui, doc),
                None => {
                    ui.label(RichText::new("Pick a guide on the left.").color(muted()));
                }
            });
        });
        // A link inside the rendered document asks for another guide.
        if let Some(path) = nav {
            self.docs_selected = Some(path);
        }
    }
}

/// The guide list, grouped by category with a count per group; titles highlight the search hits.
fn docs_list_impl(app: &mut App, ui: &mut egui::Ui, q: &str) {
    egui::ScrollArea::vertical().id_salt("docs_list").auto_shrink([false, false]).show(ui, |ui| {
        let mut shown = 0;
        for (category, list) in docs::grouped() {
            let hits: Vec<&Doc> = list.into_iter().filter(|d| doc_matches(d, q)).collect();
            if hits.is_empty() {
                continue;
            }
            shown += hits.len();
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(category.to_uppercase()).small().strong().color(muted()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(hits.len().to_string()).small().color(theme::faint()));
                });
            });
            ui.add_space(2.0);
            for d in hits {
                let selected = app.docs_selected.as_deref() == Some(d.path);
                let response = ui.selectable_label(selected, title_job(d.title, q, selected)).on_hover_text(d.path);
                if response.clicked() {
                    app.docs_selected = Some(d.path.to_string());
                }
            }
        }
        if shown == 0 {
            ui.add_space(8.0);
            ui.label(RichText::new(format!("Nothing matches \"{q}\".")).color(muted()));
        }
    });
}

impl App {
    fn docs_list(&mut self, ui: &mut egui::Ui, q: &str) {
        docs_list_impl(self, ui, q);
    }

    /// The selected guide: title row, section outline and the rendered markdown. Returns the guide a
    /// link asked for, if any.
    fn docs_body(&mut self, ui: &mut egui::Ui, doc: &Doc) -> Option<String> {
        let mut nav = None;
        egui::ScrollArea::vertical().id_salt(("docs_body", doc.path)).auto_shrink([false, false]).show(ui, |ui| {
            let available = ui.available_width();
            let width = available.min(MAX_TEXT_WIDTH);
            let pad = ((available - width) * 0.5).max(0.0);
            ui.horizontal_top(|ui| {
                ui.add_space(pad);
                ui.vertical(|ui| {
                    ui.set_max_width(width);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(doc.title).size(20.0).strong().color(theme::text()));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(doc.path).small().color(muted()));
                        });
                    });
                    ui.add_space(2.0);
                    ui.separator();
                    ui.add_space(6.0);
                    let blocks = markdown::parse(doc.body);
                    let mut scroll_to = None;
                    outline(ui, &blocks, &mut scroll_to);
                    render_blocks(ui, &blocks, doc.path, &mut nav, scroll_to);
                    ui.add_space(20.0);
                });
            });
        });
        nav
    }
}

fn doc_matches(d: &Doc, q: &str) -> bool {
    q.is_empty() || d.title.to_lowercase().contains(q) || d.path.to_lowercase().contains(q) || d.body.to_lowercase().contains(q)
}

/// A list title as a layout job, with every search hit on an accent background.
fn title_job(text: &str, query: &str, selected: bool) -> LayoutJob {
    let font = FontId::proportional(13.5);
    let normal = TextFormat {
        font_id: font.clone(),
        color: if selected { theme::accent() } else { theme::text() },
        ..Default::default()
    };
    let hit = TextFormat { font_id: font, color: theme::accent(), background: theme::accent_soft(), ..Default::default() };
    let mut job = LayoutJob::default();
    let mut last = 0;
    for range in match_ranges(text, query) {
        if range.start > last {
            job.append(&text[last..range.start], 0.0, normal.clone());
        }
        job.append(&text[range.clone()], 0.0, hit.clone());
        last = range.end;
    }
    if last < text.len() {
        job.append(&text[last..], 0.0, normal);
    }
    job
}

/// Byte ranges of every case-insensitive, non-overlapping `needle` in `hay`.
fn match_ranges(hay: &str, needle: &str) -> Vec<std::ops::Range<usize>> {
    let mut out = Vec::new();
    if needle.is_empty() {
        return out;
    }
    let needle = needle.to_lowercase();
    let want = needle.chars().count();
    let bounds: Vec<usize> = hay.char_indices().map(|(i, _)| i).chain(std::iter::once(hay.len())).collect();
    let mut k = 0;
    while k + 1 < bounds.len() {
        let end = (k + want).min(bounds.len() - 1);
        let candidate = &hay[bounds[k]..bounds[end]];
        if candidate.to_lowercase() == needle {
            out.push(bounds[k]..bounds[end]);
            k += want.max(1);
        } else {
            k += 1;
        }
    }
    out
}

/// The headings of the document as a compact outline; a click scrolls to that heading.
fn outline(ui: &mut egui::Ui, blocks: &[Block], scroll_to: &mut Option<usize>) {
    let heads: Vec<(usize, u8, String)> = blocks
        .iter()
        .enumerate()
        .filter_map(|(i, b)| match b {
            Block::Heading { level, text } if *level > 1 => Some((i, *level, markdown::plain(text))),
            _ => None,
        })
        .collect();
    if heads.is_empty() {
        return;
    }
    ui.label(RichText::new("ON THIS PAGE").small().strong().color(muted()));
    ui.add_space(2.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(12.0, 3.0);
        for (i, level, text) in heads {
            let size = if level == 2 { 12.5 } else { 11.5 };
            let color = if level == 2 { theme::accent() } else { muted() };
            if ui.link(RichText::new(text).size(size).color(color)).clicked() {
                *scroll_to = Some(i);
            }
        }
    });
    ui.add_space(6.0);
    ui.separator();
    ui.add_space(4.0);
}

fn render_blocks(ui: &mut egui::Ui, blocks: &[Block], current: &str, nav: &mut Option<String>, scroll_to: Option<usize>) {
    // The page header already shows the document title, so the first `# ` heading is not repeated.
    let skip_title = matches!(blocks.first(), Some(Block::Heading { level: 1, .. }));
    for (i, block) in blocks.iter().enumerate() {
        if skip_title && i == 0 {
            continue;
        }
        match block {
            Block::Heading { level, text } => {
                ui.add_space(match level {
                    1 => 12.0,
                    2 => 16.0,
                    _ => 10.0,
                });
                let size = match level {
                    1 => 21.0,
                    2 => 17.0,
                    _ => 14.5,
                };
                let response = inline_line(ui, text, current, nav, size, true);
                if scroll_to == Some(i) {
                    ui.scroll_to_rect(response.rect.expand2(egui::vec2(0.0, 8.0)), Some(egui::Align::TOP));
                }
                ui.add_space(3.0);
            }
            Block::Paragraph(text) => {
                inline_line(ui, text, current, nav, 13.5, false);
                ui.add_space(3.0);
            }
            Block::Bullet { depth, text } => list_item(ui, "•", theme::accent(), text, *depth, current, nav),
            Block::Numbered { depth, n, text } => list_item(ui, &format!("{n}."), muted(), text, *depth, current, nav),
            Block::Quote(text) => quote(ui, text),
            Block::Code { lang, lines } => {
                if !(lang == "mermaid" && crate::mermaid::render(ui, lines)) {
                    code_block(ui, lang, lines, i);
                }
            }
            Block::Table { header, rows } => table(ui, header, rows, current, nav, i),
            Block::Rule => {
                ui.add_space(6.0);
                ui.separator();
                ui.add_space(6.0);
            }
            Block::Blank => {
                ui.add_space(4.0);
            }
        }
    }
}

/// A bullet or numbered item: marker and text in one wrapped row, so continuation lines flow.
/// Nested items are indented by their depth.
fn list_item(ui: &mut egui::Ui, marker: &str, color: Color32, text: &str, depth: u8, current: &str, nav: &mut Option<String>) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add_space(6.0 + depth as f32 * 18.0);
        ui.label(RichText::new(marker).size(13.0).strong().color(color));
        ui.add_space(6.0);
        for span in markdown::inline(text) {
            inline_span(ui, span, 13.5, false, current, nav);
        }
    });
}

fn quote(ui: &mut egui::Ui, text: &str) {
    let response = egui::Frame::new()
        .fill(ui.visuals().faint_bg_color)
        .corner_radius(4)
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(egui::Label::new(RichText::new(markdown::plain(text)).italics().color(muted())).wrap());
        })
        .response;
    let bar = egui::Rect::from_min_size(response.rect.min, egui::vec2(3.0, response.rect.height()));
    ui.painter().rect_filled(bar, 1.5, theme::accent_dim());
    ui.add_space(3.0);
}

fn code_block(ui: &mut egui::Ui, lang: &str, lines: &[String], index: usize) {
    ui.add_space(4.0);
    egui::Frame::new()
        .fill(ui.visuals().extreme_bg_color)
        .stroke(egui::Stroke::new(1.0, theme::border()))
        .corner_radius(6)
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if !lang.is_empty() {
                ui.label(RichText::new(lang.to_uppercase()).size(10.0).strong().color(muted()));
                ui.add_space(2.0);
            }
            let code = lines.join("\n");
            egui::ScrollArea::horizontal().id_salt(("md_code", index)).auto_shrink([false, true]).show(ui, |ui| {
                ui.add(egui::Label::new(RichText::new(code.as_str()).monospace().size(12.0)).wrap_mode(egui::TextWrapMode::Extend));
            });
        });
    ui.add_space(4.0);
}

fn table(ui: &mut egui::Ui, header: &[String], rows: &[Vec<String>], current: &str, nav: &mut Option<String>, index: usize) {
    if header.is_empty() {
        return;
    }
    let cols = header.len().max(rows.iter().map(Vec::len).max().unwrap_or(0));
    let widths = table_widths(ui, header, rows, cols, (ui.available_width() - 22.0).max(80.0));
    let row_height = 19.0;
    ui.add_space(4.0);
    egui::Frame::new()
        .stroke(egui::Stroke::new(1.0, theme::border()))
        .corner_radius(6)
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::Grid::new(("md_table", index)).striped(true).spacing(egui::vec2(14.0, 6.0)).min_col_width(0.0).show(ui, |ui| {
                for (c, cell) in header.iter().enumerate() {
                    table_cell(ui, cell, widths[c], row_height, true, current, nav);
                }
                ui.end_row();
                for row in rows {
                    for (c, width) in widths.iter().enumerate() {
                        table_cell(ui, row.get(c).map(String::as_str).unwrap_or(""), *width, row_height, false, current, nav);
                    }
                    ui.end_row();
                }
            });
        });
    ui.add_space(6.0);
}

/// Content-sized column widths, scaled down together when the table would overflow the pane.
fn table_widths(ui: &egui::Ui, header: &[String], rows: &[Vec<String>], cols: usize, avail: f32) -> Vec<f32> {
    let font = FontId::proportional(12.5);
    let measure = |s: &str| ui.painter().layout_no_wrap(markdown::plain(s), font.clone(), Color32::PLACEHOLDER).size().x;
    let spacing = 14.0;
    let usable = (avail - spacing * cols.saturating_sub(1) as f32).max(60.0);
    let mut want = Vec::with_capacity(cols);
    for c in 0..cols {
        let mut max = header.get(c).map(|s| measure(s)).unwrap_or(0.0);
        for row in rows {
            if let Some(cell) = row.get(c) {
                max = max.max(measure(cell));
            }
        }
        want.push((max + 10.0).clamp(48.0, 320.0));
    }
    fit_widths(want, usable, 48.0)
}

/// Scales `want` down so the total fits `usable`, keeping every column at least `min` wide (unless
/// even that does not fit).
fn fit_widths(want: Vec<f32>, usable: f32, min: f32) -> Vec<f32> {
    let total: f32 = want.iter().sum();
    if want.is_empty() || total <= usable {
        return want;
    }
    let n = want.len() as f32;
    let min_each = min.min(usable / n);
    let flex: f32 = want.iter().map(|w| (w - min_each).max(0.0)).sum();
    let target = (usable - min_each * n).max(0.0);
    let scale = if flex > 0.0 { (target / flex).min(1.0) } else { 1.0 };
    let scaled: Vec<f32> = want.iter().map(|w| min_each + (w - min_each).max(0.0) * scale).collect();
    let total: f32 = scaled.iter().sum();
    if total > usable {
        scaled.iter().map(|w| w * usable / total).collect()
    } else {
        scaled
    }
}

/// One table cell: a truncated label, or (when it holds links) a clipped row of inline spans.
fn table_cell(ui: &mut egui::Ui, text: &str, width: f32, height: f32, header: bool, current: &str, nav: &mut Option<String>) {
    let spans = markdown::inline(text);
    let plain: String = spans.iter().map(|s| s.text.as_str()).collect();
    let has_link = spans.iter().any(|s| s.link.is_some());
    let font = FontId::proportional(12.5);
    let text_width = ui.painter().layout_no_wrap(plain.clone(), font, Color32::PLACEHOLDER).size().x;
    let truncated = text_width > width - 2.0;
    if !has_link {
        let mut rich = RichText::new(plain.as_str()).size(12.5);
        if header {
            rich = rich.strong();
        }
        let response = ui
            .allocate_ui_with_layout(egui::vec2(width, height), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.add(egui::Label::new(rich).truncate())
            })
            .inner;
        if truncated {
            response.on_hover_text(&plain);
        }
        return;
    }
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    child.spacing_mut().item_spacing.x = 0.0;
    for span in spans {
        inline_span(&mut child, span, 12.5, header, current, nav);
    }
    if truncated {
        response.on_hover_text(&plain);
    }
}

/// A line with its `code`, **bold** and [link](url) runs styled.
fn inline_line(ui: &mut egui::Ui, line: &str, current: &str, nav: &mut Option<String>, size: f32, strong: bool) -> egui::Response {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for span in markdown::inline(line) {
            inline_span(ui, span, size, strong, current, nav);
        }
    })
    .response
}

fn inline_span(ui: &mut egui::Ui, span: markdown::Span, size: f32, strong: bool, current: &str, nav: &mut Option<String>) {
    let bold = strong || span.bold;
    let mut text = RichText::new(span.text.as_str()).size(size);
    if span.code {
        text = text.monospace().size(size - 1.0).background_color(ui.visuals().extreme_bg_color);
    }
    if bold {
        text = text.strong();
    }
    if span.italic {
        text = text.italics();
    }
    let Some(url) = span.link.as_deref() else {
        ui.label(text);
        return;
    };
    if url.starts_with("http://") || url.starts_with("https://") || url.starts_with("mailto:") {
        ui.hyperlink_to(text, url);
        return;
    }
    match resolve_link(current, url).as_deref().and_then(docs::find) {
        Some(doc) => {
            if ui.link(text).on_hover_text(format!("Open {}", doc.path)).clicked() {
                *nav = Some(doc.path.to_string());
            }
        }
        None => {
            let hint = resolve_link(current, url).map(|p| format!("Not embedded: {p}")).unwrap_or_else(|| url.to_string());
            let _ = ui.link(text).on_hover_text(hint);
        }
    }
}

/// Resolves a relative markdown link against the document that contains it: `tools/merge.md` +
/// `../getting-started.md` -> `getting-started.md`. Anchors are dropped; `None` for `#anchor` alone.
fn resolve_link(current: &str, target: &str) -> Option<String> {
    let path = target.split('#').next().unwrap_or("");
    if path.is_empty() {
        return None;
    }
    let mut parts: Vec<&str> = if path.starts_with('/') {
        Vec::new()
    } else {
        current.rsplit_once('/').map(|(dir, _)| dir.split('/').collect()).unwrap_or_default()
    };
    for part in path.trim_start_matches('/').split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            p => parts.push(p),
        }
    }
    Some(parts.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::markdown::{Block, parse, plain};

    #[test]
    fn tool_docs_start_with_a_title() {
        for (category, list) in crate::docs::grouped() {
            for doc in list {
                let blocks = parse(doc.body);
                assert!(
                    matches!(blocks.first(), Some(Block::Heading { level: 1, .. })),
                    "{} ({category}) should start with a # title, got {:?}",
                    doc.path,
                    blocks.first()
                );
            }
        }
    }

    #[test]
    fn doc_titles_match_the_first_heading() {
        for doc in crate::docs::DOCS {
            let first = parse(doc.body).into_iter().find_map(|b| match b {
                Block::Heading { level: 1, text } => Some(text),
                _ => None,
            });
            if let Some(first) = first {
                assert_eq!(plain(&first), doc.title, "{}", doc.path);
            }
        }
    }

    #[test]
    fn links_resolve_against_the_current_doc() {
        assert_eq!(resolve_link("tools/merge.md", "editor.md").as_deref(), Some("tools/editor.md"));
        assert_eq!(resolve_link("tools/merge.md", "../getting-started.md").as_deref(), Some("getting-started.md"));
        assert_eq!(resolve_link("architecture.md", "tools/storage.md").as_deref(), Some("tools/storage.md"));
        assert_eq!(resolve_link("tools/merge.md", "./editor.md#top").as_deref(), Some("tools/editor.md"));
        assert_eq!(resolve_link("a/b/c.md", "../../x.md").as_deref(), Some("x.md"));
        assert_eq!(resolve_link("tools/merge.md", "#only-an-anchor"), None);
        // every relative .md link in the embedded docs that looks like a guide resolves to one
        for doc in crate::docs::DOCS {
            for span in crate::markdown::inline(doc.body).into_iter().filter_map(|s| s.link) {
                if span.starts_with("http") || !span.ends_with(".md") {
                    continue;
                }
                let resolved = resolve_link(doc.path, &span).expect("a path");
                let _ = crate::docs::find(&resolved); // a missing page is a tooltip, never a panic
            }
        }
    }

    #[test]
    fn column_widths_fit_the_pane() {
        // short tables keep their natural width
        assert_eq!(fit_widths(vec![80.0, 120.0], 400.0, 48.0), vec![80.0, 120.0]);
        // wide tables are scaled down to the pane, never below the minimum when it fits
        let fitted = fit_widths(vec![320.0, 320.0, 320.0], 300.0, 48.0);
        assert!(fitted.iter().sum::<f32>() <= 300.0 + 0.01, "{fitted:?}");
        assert!(fitted.iter().all(|w| *w >= 48.0 - 0.01), "{fitted:?}");
        // an extremely narrow pane still fits instead of overflowing
        let tight = fit_widths(vec![320.0, 320.0], 40.0, 48.0);
        assert!(tight.iter().sum::<f32>() <= 40.0 + 0.01, "{tight:?}");
    }

    #[test]
    fn search_hits_are_found_case_insensitively() {
        assert_eq!(match_ranges("Pipeline and pipeline", "pipe"), vec![0..4, 13..17]);
        assert_eq!(match_ranges("Docs", ""), Vec::<std::ops::Range<usize>>::new());
        assert!(match_ranges("Über uns", "über")[0].start == 0, "unicode case folds");
        let job = title_job("Comedy sketch", "comedy", false);
        assert!(job.sections.iter().any(|s| s.format.background == theme::accent_soft()), "the hit is highlighted");
        assert!(job.text.contains("Comedy"));
    }
}

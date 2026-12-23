//! Mermaid flowcharts for the Docs page: `graph`/`flowchart` with subgraphs, node shapes,
//! labelled and dotted edges. Parsed into a small graph, laid out in layers (longest-path
//! layering plus barycentre ordering) and drawn with egui shapes.
//!
//! Anything that is not a flowchart (`sequenceDiagram`, `pie`, ...) is left alone, so the
//! docs page falls back to showing it as a code block.

use std::collections::HashMap;

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Stroke, StrokeKind, Vec2};

use crate::theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    Td,
    Bt,
    Lr,
    Rl,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Rect,
    Round,
    Stadium,
    Circle,
    Diamond,
    Cylinder,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub id: String,
    pub label: String,
    pub shape: Shape,
    /// Id of the `subgraph` the node was declared in.
    pub group: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub label: String,
    pub dotted: bool,
    pub thick: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    pub id: String,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Graph {
    pub dir: Dir,
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub groups: Vec<Group>,
}

// ---------------------------------------------------------------- parsing
impl Graph {
    /// Parses mermaid lines; `None` when it is not a flowchart we understand.
    pub fn parse(lines: &[String]) -> Option<Graph> {
        let mut g = Graph { dir: Dir::Td, nodes: Vec::new(), edges: Vec::new(), groups: Vec::new() };
        let mut started = false;
        let mut group: Option<String> = None;
        for raw in lines {
            let line = raw.trim();
            if line.is_empty() || line.starts_with("%%") {
                continue;
            }
            if !started {
                let mut words = line.split_whitespace();
                match words.next() {
                    Some("graph") | Some("flowchart") => {
                        g.dir = match words.next().unwrap_or("TD") {
                            "BT" => Dir::Bt,
                            "LR" => Dir::Lr,
                            "RL" => Dir::Rl,
                            _ => Dir::Td,
                        };
                        started = true;
                        continue;
                    }
                    _ => return None,
                }
            }
            if let Some(rest) = line.strip_prefix("subgraph") {
                let (id, title) = split_group_ref(rest.trim());
                group = Some(id.clone());
                g.groups.push(Group { id, title });
                continue;
            }
            if line == "end" {
                group = None;
                continue;
            }
            if ["style ", "classDef ", "class ", "click ", "linkStyle "].iter().any(|k| line.starts_with(k)) {
                continue;
            }
            g.chain(line, group.as_deref());
        }
        // an edge may name a subgraph: it anchors to the group box, it is not a node of its own
        g.nodes.retain(|n| !g.groups.iter().any(|gr| gr.id == n.id));
        if g.nodes.is_empty() { None } else { Some(g) }
    }

    fn node(&mut self, id: &str) -> &mut Node {
        if let Some(i) = self.nodes.iter().position(|n| n.id == id) {
            return &mut self.nodes[i];
        }
        self.nodes.push(Node { id: id.to_string(), label: id.to_string(), shape: Shape::Rect, group: None });
        self.nodes.last_mut().expect("just pushed")
    }

    /// One line of the flowchart: `A[x] -->|label| B --> C`.
    fn chain(&mut self, line: &str, group: Option<&str>) {
        let mut rest = line.trim_start();
        let mut prev: Option<String> = None;
        let mut label = String::new();
        let (mut dotted, mut thick) = (false, false);
        while let Some((id, shape, text, after)) = node_ref(rest) {
            let node = self.node(&id);
            if let Some(gr) = group
                && node.group.is_none()
            {
                node.group = Some(gr.to_string());
            }
            if let Some(text) = text {
                node.label = text;
                node.shape = shape;
            }
            if let Some(from) = &prev {
                self.edges.push(Edge { from: from.clone(), to: id.clone(), label: std::mem::take(&mut label), dotted, thick });
            }
            prev = Some(id);
            rest = after.trim_start();
            match arrow(rest) {
                Some((after, d, th)) => {
                    dotted = d;
                    thick = th;
                    rest = after.trim_start();
                }
                None => break,
            }
            if let Some(inner) = rest.strip_prefix('|')
                && let Some(end) = inner.find('|')
            {
                label = inner[..end].trim().trim_matches('"').to_string();
                rest = inner[end + 1..].trim_start();
            }
        }
    }
}

/// `GUI["title"]` or a bare `title` after `subgraph` -> (id, title).
fn split_group_ref(s: &str) -> (String, String) {
    let id_len = s.chars().take_while(|c| c.is_alphanumeric() || *c == '_').count();
    if id_len == 0 {
        return (s.to_string(), s.to_string());
    }
    let id = &s[..id_len];
    let rest = s[id_len..].trim();
    let title = if let Some(rest) = rest.strip_prefix('[') {
        rest.trim_end_matches(']').trim().trim_matches('"').to_string()
    } else if rest.is_empty() {
        id.to_string()
    } else {
        rest.to_string()
    };
    (id.to_string(), title)
}

/// `A`, `A[text]`, `A(text)`, `A((text))`, `A{text}`, `A[(text)]`, `A([text])` at the start of `s`.
fn node_ref(s: &str) -> Option<(String, Shape, Option<String>, &str)> {
    let id_len = s.chars().take_while(|c| c.is_alphanumeric() || *c == '_').count();
    if id_len == 0 {
        return None;
    }
    let id = s[..id_len].to_string();
    let after = &s[id_len..];
    for (open, close, shape) in [
        ("([", "])", Shape::Stadium),
        ("((", "))", Shape::Circle),
        ("[(", ")]", Shape::Cylinder),
        ("[", "]", Shape::Rect),
        ("(", ")", Shape::Round),
        ("{", "}", Shape::Diamond),
    ] {
        if let Some(inner) = after.strip_prefix(open)
            && let Some(end) = inner.find(close)
        {
            let text = inner[..end].trim().trim_matches('"').to_string();
            return Some((id, shape, Some(text), &inner[end + close.len()..]));
        }
    }
    Some((id, Shape::Rect, None, after))
}

/// An edge operator -> (rest of the line, dotted, thick).
fn arrow(s: &str) -> Option<(&str, bool, bool)> {
    for (pat, dotted, thick) in [
        ("-.->", true, false),
        ("-.", true, false),
        ("==>", false, true),
        ("===", false, true),
        ("-->", false, false),
        ("---", false, false),
        ("--o", false, false),
        ("--x", false, false),
    ] {
        if let Some(rest) = s.strip_prefix(pat) {
            return Some((rest, dotted, thick));
        }
    }
    None
}

// ---------------------------------------------------------------- layout
#[derive(Debug, Clone)]
pub struct PlacedNode {
    pub rect: Rect,
    pub label: String,
    pub shape: Shape,
}

#[derive(Debug, Clone)]
pub struct PlacedEdge {
    pub points: Vec<Pos2>,
    pub label: String,
    pub dotted: bool,
    pub thick: bool,
}

#[derive(Debug, Clone)]
pub struct Diagram {
    pub size: Vec2,
    pub nodes: Vec<PlacedNode>,
    pub groups: Vec<(Rect, String)>,
    pub edges: Vec<PlacedEdge>,
}

/// Cluster-aware layered layout: each subgraph is laid out locally, then treated as one
/// unit in the outer graph (longest-path layering + barycentre ordering + packing at both
/// levels). `measure` returns the size of a label in pixels.
pub fn layout(g: &Graph, measure: &dyn Fn(&str) -> Vec2) -> Diagram {
    let vertical = matches!(g.dir, Dir::Td | Dir::Bt);
    let index: HashMap<&str, usize> = g.nodes.iter().enumerate().map(|(i, node)| (node.id.as_str(), i)).collect();

    let sizes: Vec<Vec2> = g
        .nodes
        .iter()
        .map(|node| {
            let t = measure(&node.label);
            let mut s = Vec2::new(t.x + 30.0, t.y + 18.0);
            match node.shape {
                Shape::Diamond => s = Vec2::new(s.x + 40.0, s.y + 20.0),
                Shape::Circle => {
                    let d = s.x.max(s.y) + 16.0;
                    s = Vec2::new(d, d);
                }
                _ => {}
            }
            s
        })
        .collect();

    // 1. local layout inside every subgraph
    let members: Vec<Vec<usize>> = g
        .groups
        .iter()
        .map(|gr| (0..g.nodes.len()).filter(|&i| g.nodes[i].group.as_deref() == Some(gr.id.as_str())).collect())
        .collect();
    let mut inner: Vec<Option<(Vec<Pos2>, Vec2)>> = vec![None; g.groups.len()];
    for (gi, ms) in members.iter().enumerate() {
        if ms.is_empty() {
            continue;
        }
        let slot: HashMap<usize, usize> = ms.iter().enumerate().map(|(k, &m)| (m, k)).collect();
        let inner_sizes: Vec<Vec2> = ms.iter().map(|&m| sizes[m]).collect();
        let pairs: Vec<(usize, usize)> = g
            .edges
            .iter()
            .filter_map(|e| {
                let a = slot.get(index.get(e.from.as_str())?)?;
                let b = slot.get(index.get(e.to.as_str())?)?;
                Some((*a, *b))
            })
            .filter(|(a, b)| a != b)
            .collect();
        inner[gi] = Some(pack(&inner_sizes, &pairs, vertical));
    }

    // 2. units: a subgraph is one unit, an ungrouped node is its own
    let pad = Vec2::new(20.0, 16.0);
    let title_h = 26.0;
    let mut unit_sizes: Vec<Vec2> = Vec::new();
    let mut unit_group: Vec<Option<usize>> = Vec::new();
    let mut node_unit: Vec<Option<usize>> = vec![None; g.nodes.len()];
    for (gi, ms) in members.iter().enumerate() {
        if ms.is_empty() {
            continue;
        }
        let (_, inner_size) = inner[gi].as_ref().expect("laid out above");
        unit_sizes.push(*inner_size + Vec2::new(pad.x * 2.0, pad.y * 2.0 + title_h));
        unit_group.push(Some(gi));
        for &m in ms {
            node_unit[m] = Some(unit_sizes.len() - 1);
        }
    }
    for i in 0..g.nodes.len() {
        if node_unit[i].is_none() {
            unit_sizes.push(sizes[i]);
            unit_group.push(None);
            node_unit[i] = Some(unit_sizes.len() - 1);
        }
    }

    // 3. layer the units by the edges between them
    let group_unit: HashMap<&str, usize> = g
        .groups
        .iter()
        .enumerate()
        .filter_map(|(gi, gr)| unit_group.iter().position(|u| *u == Some(gi)).map(|u| (gr.id.as_str(), u)))
        .collect();
    let unit_of = |id: &str| -> Option<usize> {
        if let Some(&u) = group_unit.get(id) {
            return Some(u);
        }
        index.get(id).and_then(|&i| node_unit[i])
    };
    let pairs: Vec<(usize, usize)> = g.edges.iter().filter_map(|e| Some((unit_of(&e.from)?, unit_of(&e.to)?))).filter(|(a, b)| a != b).collect();
    let (unit_pos, _) = pack(&unit_sizes, &pairs, vertical);

    // 4. expand the units back into node rects and group boxes
    let mut rects = vec![Rect::NOTHING; g.nodes.len()];
    let mut group_rects: Vec<Option<Rect>> = vec![None; g.groups.len()];
    for (u, &p) in unit_pos.iter().enumerate() {
        let r = Rect::from_min_size(p, unit_sizes[u]);
        match unit_group[u] {
            Some(gi) => {
                let (inner_pos, _) = inner[gi].as_ref().expect("laid out above");
                for (k, &m) in members[gi].iter().enumerate() {
                    rects[m] = Rect::from_min_size(r.min + inner_pos[k].to_vec2() + Vec2::new(pad.x, pad.y + title_h), sizes[m]);
                }
                group_rects[gi] = Some(r);
            }
            None => {
                let i = node_unit.iter().position(|u2| *u2 == Some(u)).expect("every unit has a node");
                rects[i] = r;
            }
        }
    }
    let groups: Vec<(Rect, String)> = g
        .groups
        .iter()
        .zip(&group_rects)
        .filter_map(|(gr, r)| r.map(|r| (r, gr.title.clone())))
        .collect();

    // normalise so everything starts at the margin
    let bbox = rects.iter().chain(groups.iter().map(|(r, _)| r)).fold(Rect::NOTHING, |acc, r| acc.union(*r));
    let margin = Vec2::splat(14.0);
    let shift = margin - bbox.min.to_vec2();
    for r in &mut rects {
        *r = r.translate(shift);
    }
    let mut groups = groups;
    for (r, _) in &mut groups {
        *r = r.translate(shift);
    }

    // edges between boxes (a subgraph id anchors to its group box)
    let anchor = |id: &str| -> Option<Rect> {
        if let Some(&i) = index.get(id) {
            return Some(rects[i]);
        }
        g.groups.iter().position(|gr| gr.id == id).and_then(|gi| group_rects[gi]).map(|r| r.translate(shift))
    };
    let mut edges = Vec::new();
    for e in &g.edges {
        let (Some(a), Some(b)) = (anchor(&e.from), anchor(&e.to)) else {
            continue;
        };
        let points = if a == b {
            vec![
                Pos2::new(a.right(), a.center().y - 8.0),
                Pos2::new(a.right() + 26.0, a.center().y - 22.0),
                Pos2::new(a.right() + 26.0, a.center().y + 22.0),
                Pos2::new(a.right(), a.center().y + 8.0),
            ]
        } else {
            vec![exit(a, b.center()), exit(b, a.center())]
        };
        edges.push(PlacedEdge { points, label: e.label.clone(), dotted: e.dotted, thick: e.thick });
    }

    let all = rects.iter().chain(groups.iter().map(|(r, _)| r)).fold(Rect::NOTHING, |acc, r| acc.union(*r));
    Diagram {
        size: all.max.to_vec2() + margin,
        nodes: rects
            .iter()
            .zip(&g.nodes)
            .map(|(rect, node)| PlacedNode { rect: *rect, label: node.label.clone(), shape: node.shape })
            .collect(),
        groups,
        edges,
    }
}

/// The layered packing shared by the outer graph and the inside of a subgraph:
/// longest-path layering, barycentre ordering, then coordinates. Returns positions
/// starting at (0, 0) and the total size.
fn pack(sizes: &[Vec2], pairs: &[(usize, usize)], vertical: bool) -> (Vec<Pos2>, Vec2) {
    let n = sizes.len();
    if n == 0 {
        return (Vec::new(), Vec2::ZERO);
    }
    // longest-path layering; a few relaxations also settle most cycles
    let mut layer = vec![0usize; n];
    for _ in 0..n {
        let mut changed = false;
        for &(a, b) in pairs {
            if a != b && layer[b] <= layer[a] {
                layer[b] = layer[a] + 1;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let layers = layer.iter().max().map(|m| m + 1).unwrap_or(1);

    let mut order: Vec<Vec<usize>> = vec![Vec::new(); layers];
    for (i, l) in layer.iter().enumerate() {
        order[*l].push(i);
    }
    let mut neighbors: Vec<Vec<usize>> = vec![Vec::new(); n];
    for &(a, b) in pairs {
        if a != b {
            neighbors[a].push(b);
            neighbors[b].push(a);
        }
    }
    for _ in 0..4 {
        for l in 1..layers {
            barycentre(&mut order, l, &neighbors);
        }
        for l in (0..layers.saturating_sub(1)).rev() {
            barycentre(&mut order, l, &neighbors);
        }
    }

    let gap_along = 54.0;
    let gap_across = 30.0;
    let extent = |i: usize| if vertical { sizes[i].y } else { sizes[i].x };
    let across = |i: usize| if vertical { sizes[i].x } else { sizes[i].y };

    // along-flow offset of every layer, and the biggest item in it
    let mut along = vec![0.0f32; layers];
    let mut widest = vec![0.0f32; layers];
    let mut u = 0.0;
    for l in 0..layers {
        widest[l] = order[l].iter().map(|&i| extent(i)).fold(0.0f32, f32::max);
        along[l] = u;
        u += widest[l] + gap_along;
    }
    let total_along = (u - gap_along).max(0.0);

    let mut positions = vec![Pos2::ZERO; n];
    let mut total_across = 0.0f32;
    for l in 0..layers {
        let total: f32 = order[l].iter().map(|&i| across(i)).sum::<f32>() + gap_across * (order[l].len().saturating_sub(1)) as f32;
        total_across = total_across.max(total);
        let mut v = -total / 2.0;
        for &i in &order[l] {
            let u0 = along[l] + (widest[l] - extent(i)) / 2.0;
            positions[i] = if vertical { Pos2::new(v, u0) } else { Pos2::new(u0, v) };
            v += across(i) + gap_across;
        }
    }
    let min_x = positions.iter().map(|p| p.x).fold(f32::INFINITY, f32::min);
    let min_y = positions.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
    for p in &mut positions {
        p.x -= min_x;
        p.y -= min_y;
    }
    let size = if vertical { Vec2::new(total_across, total_along) } else { Vec2::new(total_along, total_across) };
    (positions, size)
}

/// Reorders one layer by the mean position of each node's neighbours in the other layers.
fn barycentre(order: &mut [Vec<usize>], l: usize, neighbors: &[Vec<usize>]) {
    let mut pos: HashMap<usize, f32> = HashMap::new();
    for row in order.iter() {
        for (k, &node) in row.iter().enumerate() {
            pos.insert(node, k as f32);
        }
    }
    let mut keyed: Vec<(f32, usize)> = order[l]
        .iter()
        .map(|&node| {
            let ns: Vec<f32> = neighbors[node].iter().filter_map(|n2| pos.get(n2).copied()).collect();
            let key = if ns.is_empty() { pos[&node] } else { ns.iter().sum::<f32>() / ns.len() as f32 };
            (key, node)
        })
        .collect();
    keyed.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    order[l] = keyed.into_iter().map(|(_, node)| node).collect();
}

/// Where a ray from the centre of `rect` toward `toward` leaves the rect.
fn exit(rect: Rect, toward: Pos2) -> Pos2 {
    let c = rect.center();
    let d = toward - c;
    let mut t = f32::INFINITY;
    if d.x.abs() > 1e-3 {
        t = t.min((rect.width() / 2.0) / d.x.abs());
    }
    if d.y.abs() > 1e-3 {
        t = t.min((rect.height() / 2.0) / d.y.abs());
    }
    if !t.is_finite() {
        return c;
    }
    c + d * t
}

// ---------------------------------------------------------------- rendering
/// Draws the mermaid block; `false` when it is not a flowchart (the caller shows code instead).
pub fn render(ui: &mut egui::Ui, lines: &[String]) -> bool {
    let Some(graph) = Graph::parse(lines) else {
        return false;
    };
    let base = 12.5;
    let measure_font = FontId::proportional(base);
    let measure = |s: &str| ui.painter().layout_no_wrap(s.to_owned(), measure_font.clone(), Color32::PLACEHOLDER).size();
    let d = layout(&graph, &measure);
    let avail = ui.available_width();
    let scale = if d.size.x > avail && d.size.x > 0.0 { avail / d.size.x } else { 1.0 };
    let (rect, _resp) = ui.allocate_exact_size(d.size * scale, egui::Sense::hover());
    if !ui.is_rect_visible(rect) {
        return true;
    }
    let painter = ui.painter_at(rect);
    let xf = |p: Pos2| rect.min + p.to_vec2() * scale;
    let font = FontId::proportional(base * scale);
    let small = FontId::proportional(11.0 * scale);
    let visuals = ui.visuals().clone();
    let edge_color = theme::muted();
    let node_fill = visuals.faint_bg_color;
    let node_stroke = Stroke::new(1.0, theme::accent_dim());

    // groups first, behind everything
    for (r, title) in &d.groups {
        let r = Rect::from_min_max(xf(r.min), xf(r.max));
        painter.rect_filled(r, 6.0, visuals.extreme_bg_color);
        painter.rect_stroke(r, 6.0, Stroke::new(1.0, theme::border()), StrokeKind::Inside);
        painter.text(r.left_top() + Vec2::new(8.0, 4.0), Align2::LEFT_TOP, title, small.clone(), theme::muted());
    }

    for e in &d.edges {
        let pts: Vec<Pos2> = e.points.iter().map(|p| xf(*p)).collect();
        let stroke = Stroke::new(if e.thick { 2.5 } else { 1.4 }, edge_color);
        for pair in pts.windows(2) {
            if e.dotted {
                dashed(&painter, pair[0], pair[1], stroke);
            } else {
                painter.line_segment([pair[0], pair[1]], stroke);
            }
        }
        if pts.len() >= 2 {
            let tip = pts[pts.len() - 1];
            let from = pts[pts.len() - 2];
            let dir = tip - from;
            if dir.length() > 1.0 {
                arrow_head(&painter, tip, dir, edge_color, 7.0 * scale.max(0.7));
            }
        }
        if !e.label.is_empty() {
            let mid = pts[0] + (pts[pts.len() - 1] - pts[0]) / 2.0;
            painter.text(mid + Vec2::new(0.0, -6.0), Align2::CENTER_BOTTOM, &e.label, small.clone(), edge_color);
        }
    }

    for node in &d.nodes {
        let r = Rect::from_min_max(xf(node.rect.min), xf(node.rect.max));
        let style = NodeStyle { font: &font, text: theme::text(), fill: node_fill, stroke: node_stroke };
        draw_node(&painter, r, node.shape, &node.label, &style);
    }
    ui.add_space(6.0);
    true
}

/// How a node box looks: its label font, text colour, fill and outline.
struct NodeStyle<'a> {
    font: &'a FontId,
    text: Color32,
    fill: Color32,
    stroke: Stroke,
}

fn draw_node(painter: &egui::Painter, rect: Rect, shape: Shape, label: &str, style: &NodeStyle) {
    let (fill, stroke, text) = (style.fill, style.stroke, style.text);
    let center = rect.center();
    match shape {
        Shape::Rect => {
            painter.rect_filled(rect, 4.0, fill);
            painter.rect_stroke(rect, 4.0, stroke, StrokeKind::Inside);
        }
        Shape::Round => {
            painter.rect_filled(rect, 10.0, fill);
            painter.rect_stroke(rect, 10.0, stroke, StrokeKind::Inside);
        }
        Shape::Stadium => {
            let radius = rect.height() / 2.0;
            painter.rect_filled(rect, radius, fill);
            painter.rect_stroke(rect, radius, stroke, StrokeKind::Inside);
        }
        Shape::Circle => {
            let radius = rect.width().min(rect.height()) / 2.0;
            painter.circle_filled(center, radius, fill);
            painter.circle_stroke(center, radius, stroke);
        }
        Shape::Diamond => {
            let pts = vec![Pos2::new(center.x, rect.top()), Pos2::new(rect.right(), center.y), Pos2::new(center.x, rect.bottom()), Pos2::new(rect.left(), center.y)];
            painter.add(egui::Shape::convex_polygon(pts, fill, stroke));
        }
        Shape::Cylinder => {
            painter.rect_filled(rect, 8.0, fill);
            painter.rect_stroke(rect, 8.0, stroke, StrokeKind::Inside);
            let lid = Rect::from_center_size(Pos2::new(center.x, rect.top() + rect.width() * 0.14), Vec2::new(rect.width(), rect.width() * 0.26));
            let ellipse: Vec<Pos2> = (0..=40)
                .map(|i| {
                    let a = i as f32 / 40.0 * std::f32::consts::TAU;
                    Pos2::new(lid.center().x + lid.width() / 2.0 * a.cos(), lid.center().y + lid.height() / 2.0 * a.sin())
                })
                .collect();
            painter.add(egui::Shape::line(ellipse, stroke));
        }
    }
    painter.text(center, Align2::CENTER_CENTER, label, style.font.clone(), text);
}

/// A line split into dashes.
fn dashed(painter: &egui::Painter, a: Pos2, b: Pos2, stroke: Stroke) {
    let len = (b - a).length();
    if len < 1.0 {
        return;
    }
    let d = (b - a) / len;
    let mut t = 0.0;
    while t < len {
        let t1 = (t + 5.0).min(len);
        painter.line_segment([a + d * t, a + d * t1], stroke);
        t = t1 + 4.0;
    }
}

fn arrow_head(painter: &egui::Painter, tip: Pos2, dir: Vec2, color: Color32, size: f32) {
    let d = dir.normalized();
    let n = Vec2::new(-d.y, d.x);
    let base = tip - d * size;
    painter.add(egui::Shape::convex_polygon(vec![tip, base + n * size * 0.5, base - n * size * 0.5], color, Stroke::NONE));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(s: &str) -> Vec<String> {
        s.lines().map(str::to_string).collect()
    }

    fn measure(s: &str) -> Vec2 {
        Vec2::new(s.chars().count() as f32 * 7.0, 14.0)
    }

    #[test]
    fn parses_nodes_shapes_groups_and_labelled_edges() {
        let g = Graph::parse(&lines(
            "flowchart TD\n\
             subgraph GUI[\"the gui\"]\n\
                 App[App / pages]\n\
                 Forms[Flow forms]\n\
             end\n\
             Py[\"workflows/ Python scripts\"]\n\
             Store[(MODELS_DIR)]\n\
             App --> Forms\n\
             Forms -->|Python flow| Py\n\
             Py -.->|\"mock mode\"| Store\n\
             App --> Forms --> Py\n",
        ))
        .expect("a flowchart");
        assert_eq!(g.dir, Dir::Td);
        assert_eq!(g.groups, [Group { id: "GUI".into(), title: "the gui".into() }]);
        let node = |id: &str| g.nodes.iter().find(|n| n.id == id).unwrap();
        assert_eq!(node("App").label, "App / pages");
        assert_eq!(node("App").group.as_deref(), Some("GUI"));
        assert_eq!(node("Py").label, "workflows/ Python scripts");
        assert_eq!(node("Store").shape, Shape::Cylinder);
        // 4 edges: the chain line makes two more
        assert_eq!(g.edges.len(), 5);
        assert_eq!(g.edges[1].label, "Python flow");
        assert!(g.edges[2].dotted);
        assert_eq!(g.edges[2].label, "mock mode");
    }

    #[test]
    fn rejects_other_mermaid_diagrams() {
        assert!(Graph::parse(&lines("sequenceDiagram\n  A->>B: hi")).is_none());
        assert!(Graph::parse(&lines("pie title Pets\n  \"Dogs\": 42")).is_none());
        assert!(Graph::parse(&lines("graph LR\n  A --> B")).is_some());
    }

    #[test]
    fn shapes_parse_from_their_brackets() {
        let g = Graph::parse(&lines("graph LR\n A[box] --> B(round) --> C{diamond} --> D((circle)) --> E([stadium])\n")).unwrap();
        let shape = |id: &str| g.nodes.iter().find(|n| n.id == id).unwrap().shape;
        assert_eq!(shape("A"), Shape::Rect);
        assert_eq!(shape("B"), Shape::Round);
        assert_eq!(shape("C"), Shape::Diamond);
        assert_eq!(shape("D"), Shape::Circle);
        assert_eq!(shape("E"), Shape::Stadium);
    }

    #[test]
    fn layout_puts_targets_below_their_sources_and_boxes_do_not_overlap() {
        let g = Graph::parse(&lines("flowchart TD\n A[one] --> B[two]\n A --> C[three]\n B --> D[four]\n C --> D\n")).unwrap();
        let d = layout(&g, &measure);
        assert!(d.size.x > 0.0 && d.size.y > 0.0);
        let at = |id: &str| {
            let i = g.nodes.iter().position(|n| n.id == id).unwrap();
            d.nodes[i].rect
        };
        assert!(at("A").center().y < at("B").center().y);
        assert!(at("B").center().y < at("D").center().y);
        assert!(at("C").center().y < at("D").center().y);
        // B and C share a layer: no overlap
        assert!(!at("B").intersects(at("C")), "{:?} {:?}", at("B"), at("C"));
        // every node stays inside the reported size
        let all = Rect::from_min_size(Pos2::ZERO, d.size);
        for n in &d.nodes {
            assert!(all.contains_rect(n.rect), "{:?} not in {:?}", n.rect, all);
        }
        // every edge connects two different boxes and has an endpoint on each
        for e in &d.edges {
            let (a, b) = (e.points[0], *e.points.last().unwrap());
            assert!((a - b).length() > 1.0);
            assert!(d.nodes.iter().any(|n| n.rect.contains(a) || n.rect.expand(1.0).contains(a)));
            assert!(d.nodes.iter().any(|n| n.rect.contains(b) || n.rect.expand(1.0).contains(b)));
        }
    }

    #[test]
    fn layout_is_stable_and_group_boxes_wrap_their_members() {
        let g = Graph::parse(&lines("graph LAZY\n subgraph S[\"group\"]\n  A[a]\n  B[b]\n end\n A --> B\n A --> C[c]\n")).unwrap();
        let d1 = layout(&g, &measure);
        let d2 = layout(&g, &measure);
        assert_eq!(d1.nodes.len(), d2.nodes.len());
        for (a, b) in d1.nodes.iter().zip(&d2.nodes) {
            assert_eq!(a.rect, b.rect);
        }
        let (group, title) = &d1.groups[0];
        assert_eq!(title, "group");
        for n in &d1.nodes {
            if n.label == "a" || n.label == "b" {
                assert!(group.contains_rect(n.rect));
            }
        }
    }
}

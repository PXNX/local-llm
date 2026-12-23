//! Crossfade math shared by the editor timeline and the merge tool: clip spans with overlaps,
//! `xfade` offsets, the ffmpeg video chain and the catalog of named transitions.

use serde::{Deserialize, Serialize};

/// A transition the editor offers: a friendly name plus the ffmpeg `xfade` transition it maps to.
///
/// The enum is the catalog: [`Transition::ALL`] lists everything, [`Transition::xfade`] gives the
/// ffmpeg name and [`Transition::from_name`] resolves either spelling back to the entry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Transition {
    #[default]
    Fade,
    WipeLeft,
    WipeRight,
    WipeUp,
    WipeDown,
    Slide,
    SlideRight,
    SlideUp,
    SlideDown,
    CircleOpen,
    CircleClose,
    Zoom,
}

impl Transition {
    /// Every transition in the catalog, in display order.
    pub const ALL: [Transition; 12] = [
        Transition::Fade,
        Transition::WipeLeft,
        Transition::WipeRight,
        Transition::WipeUp,
        Transition::WipeDown,
        Transition::Slide,
        Transition::SlideRight,
        Transition::SlideUp,
        Transition::SlideDown,
        Transition::CircleOpen,
        Transition::CircleClose,
        Transition::Zoom,
    ];

    /// The friendly name, matching the serde representation (`wipe-left`, ...).
    pub fn name(self) -> &'static str {
        match self {
            Transition::Fade => "fade",
            Transition::WipeLeft => "wipe-left",
            Transition::WipeRight => "wipe-right",
            Transition::WipeUp => "wipe-up",
            Transition::WipeDown => "wipe-down",
            Transition::Slide => "slide",
            Transition::SlideRight => "slide-right",
            Transition::SlideUp => "slide-up",
            Transition::SlideDown => "slide-down",
            Transition::CircleOpen => "circle-open",
            Transition::CircleClose => "circle-close",
            Transition::Zoom => "zoom",
        }
    }

    /// The ffmpeg `xfade=transition=` value.
    pub fn xfade(self) -> &'static str {
        match self {
            Transition::Fade => "fade",
            Transition::WipeLeft => "wipeleft",
            Transition::WipeRight => "wiperight",
            Transition::WipeUp => "wipeup",
            Transition::WipeDown => "wipedown",
            Transition::Slide => "slideleft",
            Transition::SlideRight => "slideright",
            Transition::SlideUp => "slideup",
            Transition::SlideDown => "slidedown",
            Transition::CircleOpen => "circleopen",
            Transition::CircleClose => "circleclose",
            Transition::Zoom => "zoomin",
        }
    }

    /// Resolves a friendly name (`wipe-left`) or an ffmpeg name (`wipeleft`), case-insensitively.
    pub fn from_name(name: &str) -> Option<Self> {
        let wanted = name.trim().to_lowercase();
        Self::ALL
            .into_iter()
            .find(|t| t.name() == wanted || t.xfade() == wanted)
    }
}

/// Start offset and length of every clip once the fades overlap them, plus the total duration.
/// `fades[i]` is the fade between clip `i` and `i + 1`, clamped to half of both neighbours.
pub fn spans(durations: &[f32], fades: &[f32]) -> (Vec<(f32, f32)>, f32) {
    let mut spans = Vec::with_capacity(durations.len());
    let mut start = 0.0f32;
    for (i, d) in durations.iter().enumerate() {
        let len = d.max(0.5);
        spans.push((start, len));
        start += len;
        if let Some(f) = fades.get(i) {
            let next = durations.get(i + 1).map(|n| n.max(0.5)).unwrap_or(0.0);
            start -= f.max(0.0).min(len * 0.5).min(next * 0.5);
        }
    }
    (spans, start)
}

/// Offset of every `xfade` in the chain for a uniform fade: each starts `seconds` before the
/// end of the material so far.
pub fn offsets(durations: &[f32], seconds: f32) -> Vec<f32> {
    let mut out = Vec::new();
    if durations.len() < 2 || seconds <= 0.0 {
        return out;
    }
    let mut total = durations[0].max(0.5);
    for d in &durations[1..] {
        out.push((total - seconds).max(0.0));
        total += d.max(0.5) - seconds;
    }
    out
}

/// The `xfade` video chain with one transition per gap, ending in `[v]`; `None` when there is
/// nothing to fade. `names` is indexed by gap: a missing entry falls back to a plain fade.
pub fn chain_named(durations: &[f32], seconds: f32, names: &[Transition]) -> Option<String> {
    let offsets = offsets(durations, seconds);
    if offsets.is_empty() {
        return None;
    }
    let mut parts = Vec::new();
    let mut prev = "[v0]".to_string();
    for (i, offset) in offsets.iter().enumerate() {
        let out = if i + 1 == offsets.len() { "[v]".to_string() } else { format!("[vx{}]", i + 1) };
        let transition = names.get(i).copied().unwrap_or_default().xfade();
        parts.push(format!("{prev}[v{}]xfade=transition={transition}:duration={seconds}:offset={offset}{out}", i + 1));
        prev = out;
    }
    Some(parts.join(";"))
}

/// The `xfade` video chain with plain fades between every clip, ending in `[v]`.
pub fn chain(durations: &[f32], seconds: f32) -> Option<String> {
    chain_named(durations, seconds, &[])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans_overlap_and_shorten() {
        let (rects, total) = spans(&[4.0, 6.0, 2.0], &[0.0, 0.0]);
        assert_eq!(rects, [(0.0, 4.0), (4.0, 6.0), (10.0, 2.0)]);
        assert_eq!(total, 12.0);
        let (rects, total) = spans(&[4.0, 6.0, 2.0], &[1.0, 1.0]);
        assert_eq!(rects[1].0, 3.0);
        assert_eq!(rects[2].0, 8.0);
        assert_eq!(total, 10.0);
        // a fade is clamped to half of both clips, and a trailing one does nothing
        let (rects, _) = spans(&[1.0, 2.0], &[99.0]);
        assert_eq!(rects[1].0, 0.5);
        let (rects, total) = spans(&[4.0], &[1.0]);
        assert_eq!(rects, [(0.0, 4.0)]);
        assert_eq!(total, 4.0);
    }

    #[test]
    fn offsets_shrink_the_sequence() {
        assert!(offsets(&[4.0], 1.0).is_empty());
        assert!(offsets(&[4.0, 6.0], 0.0).is_empty());
        assert_eq!(offsets(&[4.0, 6.0, 2.0], 1.0), [3.0, 8.0]);
        assert_eq!(offsets(&[1.0, 2.0], 5.0), [0.0]);
    }

    #[test]
    fn chain_links_in_order() {
        assert_eq!(chain(&[4.0], 1.0), None);
        assert_eq!(chain(&[4.0, 6.0], 1.0).unwrap(), "[v0][v1]xfade=transition=fade:duration=1:offset=3[v]");
        assert_eq!(
            chain(&[4.0, 6.0, 2.0], 1.0).unwrap(),
            "[v0][v1]xfade=transition=fade:duration=1:offset=3[vx1];[vx1][v2]xfade=transition=fade:duration=1:offset=8[v]"
        );
    }

    #[test]
    fn chain_named_uses_one_transition_per_gap() {
        let names = [Transition::WipeLeft, Transition::CircleOpen];
        assert_eq!(
            chain_named(&[4.0, 6.0, 2.0], 1.0, &names).unwrap(),
            "[v0][v1]xfade=transition=wipeleft:duration=1:offset=3[vx1];[vx1][v2]xfade=transition=circleopen:duration=1:offset=8[v]"
        );
        // Missing names fall back to a fade, extra names are ignored.
        assert_eq!(
            chain_named(&[4.0, 6.0], 1.0, &[Transition::Zoom]).unwrap(),
            "[v0][v1]xfade=transition=zoomin:duration=1:offset=3[v]"
        );
        assert_eq!(
            chain_named(&[4.0, 6.0], 1.0, &names).unwrap(),
            "[v0][v1]xfade=transition=wipeleft:duration=1:offset=3[v]"
        );
        assert_eq!(chain_named(&[4.0], 1.0, &names), None);
    }

    #[test]
    fn the_catalog_covers_the_editor_transitions() {
        // Every entry has a unique friendly name and a real ffmpeg xfade name.
        let mut names: Vec<&str> = Transition::ALL.iter().map(|t| t.name()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), Transition::ALL.len());
        for t in Transition::ALL {
            assert!(!t.xfade().is_empty());
            assert_eq!(Transition::from_name(t.name()), Some(t), "{}", t.name());
            assert_eq!(Transition::from_name(t.xfade()), Some(t), "{}", t.xfade());
        }
        assert_eq!(Transition::from_name(" WIPE-LEFT "), Some(Transition::WipeLeft));
        assert_eq!(Transition::from_name("nope"), None);
        // The required catalog entries are all there.
        for name in ["fade", "wipe-left", "wipe-right", "wipe-up", "wipe-down", "slide", "circle-open", "circle-close", "zoom"] {
            assert!(Transition::from_name(name).is_some(), "missing {name}");
        }
        assert_eq!(Transition::default(), Transition::Fade);
    }
}

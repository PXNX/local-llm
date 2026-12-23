//! Crossfade math shared by the editor timeline and the merge tool: clip spans with overlaps,
//! `xfade` offsets and the ffmpeg video chain.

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

/// The `xfade` video chain, ending in `[v]`; `None` when there is nothing to fade.
pub fn chain(durations: &[f32], seconds: f32) -> Option<String> {
    let offsets = offsets(durations, seconds);
    if offsets.is_empty() {
        return None;
    }
    let mut parts = Vec::new();
    let mut prev = "[v0]".to_string();
    for (i, offset) in offsets.iter().enumerate() {
        let out = if i + 1 == offsets.len() { "[v]".to_string() } else { format!("[vx{}]", i + 1) };
        parts.push(format!("{prev}[v{}]xfade=transition=fade:duration={seconds}:offset={offset}{out}", i + 1));
        prev = out;
    }
    Some(parts.join(";"))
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
}

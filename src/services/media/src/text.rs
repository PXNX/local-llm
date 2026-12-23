//! drawtext builders for timed and animated text overlays.
//!
//! Every builder is a pure string builder: the editor timeline, the MCP service and the CLI can
//! all ask for the same filter without running ffmpeg. Positions are pixels from the top-left,
//! times are seconds on the output timeline.

use serde::{Deserialize, Serialize};

/// How a text overlay enters the frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TextAnim {
    /// Alpha fades in at `start`, holds, fades out at `end`.
    #[default]
    Fade,
    /// Slides horizontally into `x` from the right while it fades in.
    SlideLeft,
    /// Reveals one character at a time, `cps` characters per second.
    Typewriter,
}

/// One text overlay: what to draw, when, where and how it animates.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TextSpec {
    pub text: String,
    pub start: f32,
    pub end: f32,
    pub x: i32,
    pub y: i32,
    pub font_size: u32,
    pub color: String,
    pub anim: TextAnim,
    /// Fade-in/out or slide length in seconds.
    pub ramp: f32,
    /// Characters per second for the typewriter.
    pub cps: f32,
}

impl Default for TextSpec {
    fn default() -> Self {
        Self {
            text: String::new(),
            start: 0.0,
            end: 3.0,
            x: 40,
            y: 40,
            font_size: 48,
            color: "white".into(),
            anim: TextAnim::Fade,
            ramp: 0.3,
            cps: 20.0,
        }
    }
}

/// Escapes a literal for a drawtext `text=` option: backslash, the option separators and the
/// characters ffmpeg's filter graph parser treats specially.
pub fn escape_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\'' => out.push_str("\\'"),
            ':' => out.push_str("\\:"),
            '%' => out.push_str("\\%"),
            ',' => out.push_str("\\,"),
            ';' => out.push_str("\\;"),
            '[' => out.push_str("\\["),
            ']' => out.push_str("\\]"),
            '\n' => out.push_str("\\n"),
            _ => out.push(c),
        }
    }
    out
}

/// Alpha over time: 0 before `start`, a linear fade in over `ramp`, 1 in the middle, a fade out
/// before `end`, 0 after. `ramp` is clamped to half the window so the two fades never overlap.
pub fn alpha_expr(start: f32, end: f32, ramp: f32) -> String {
    if end <= start {
        return "0".into();
    }
    let ramp = ramp.max(0.0).min((end - start) / 2.0);
    if ramp <= 0.0 {
        return format!("if(between(t,{start},{end}),1,0)");
    }
    format!(
        "if(lt(t,{start}),0,if(lt(t,{start}+{ramp}),(t-{start})/{ramp},if(lt(t,{end}-{ramp}),1,if(lt(t,{end}),({end}-t)/{ramp},0))))"
    )
}

/// X position over time for a slide-in: `distance` pixels to the right of `x` before `start`,
/// easing left to exactly `x` after `ramp`. A zero ramp keeps the text at `x`.
pub fn slide_x_expr(x: i32, start: f32, ramp: f32, distance: i32) -> String {
    if ramp <= 0.0 || distance == 0 {
        return x.to_string();
    }
    let from = x + distance;
    format!("if(lt(t,{start}),{from},if(lt(t,{start}+{ramp}),{from}-(t-{start})/{ramp}*{distance},{x}))")
}

/// One drawtext filter per revealed character, joined with `,`: prefix `i` is enabled from
/// `start + i / cps` until `end`, so the overlay types itself out. Meant for short captions.
pub fn typewriter(spec: &TextSpec) -> String {
    let chars: Vec<char> = spec.text.chars().collect();
    if chars.is_empty() || spec.end <= spec.start {
        return String::new();
    }
    let cps = spec.cps.max(1.0);
    let mut filters = Vec::with_capacity(chars.len());
    for i in 0..chars.len() {
        let prefix: String = chars[..=i].iter().collect();
        let at = spec.start + i as f32 / cps;
        filters.push(format!(
            "drawtext=text='{}':x={}:y={}:fontsize={}:fontcolor={}:enable='gte(t,{at})*lt(t,{})'",
            escape_text(&prefix),
            spec.x,
            spec.y,
            spec.font_size,
            spec.color,
            spec.end
        ));
    }
    filters.join(",")
}

/// The drawtext filter(s) for a spec: a fade, a slide-in or a typewriter reveal. Empty text
/// produces an empty string, so callers can concatenate the result unconditionally.
pub fn drawtext(spec: &TextSpec) -> String {
    if spec.text.is_empty() || spec.end <= spec.start {
        return String::new();
    }
    match spec.anim {
        TextAnim::Fade => format!(
            "drawtext=text='{}':x={}:y={}:fontsize={}:fontcolor={}:alpha='{}':enable='between(t,{},{})'",
            escape_text(&spec.text),
            spec.x,
            spec.y,
            spec.font_size,
            spec.color,
            alpha_expr(spec.start, spec.end, spec.ramp),
            spec.start,
            spec.end
        ),
        TextAnim::SlideLeft => format!(
            "drawtext=text='{}':x='{}':y={}:fontsize={}:fontcolor={}:alpha='{}':enable='between(t,{},{})'",
            escape_text(&spec.text),
            slide_x_expr(spec.x, spec.start, spec.ramp, (spec.font_size * 2) as i32),
            spec.y,
            spec.font_size,
            spec.color,
            alpha_expr(spec.start, spec.end, spec.ramp),
            spec.start,
            spec.end
        ),
        TextAnim::Typewriter => typewriter(spec),
    }
}

/// The drawtext filters for a whole overlay track, joined with `,`.
pub fn drawtext_chain(specs: &[TextSpec]) -> String {
    specs.iter().map(drawtext).filter(|f| !f.is_empty()).collect::<Vec<_>>().join(",")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_escaped_for_drawtext() {
        assert_eq!(escape_text("plain"), "plain");
        assert_eq!(escape_text("a:b"), "a\\:b");
        assert_eq!(escape_text("it's"), "it\\'s");
        assert_eq!(escape_text("100%"), "100\\%");
        assert_eq!(escape_text("a,b;c[d]"), "a\\,b\\;c\\[d\\]");
        assert_eq!(escape_text("back\\slash"), "back\\\\slash");
    }

    #[test]
    fn alpha_fades_in_and_out() {
        assert_eq!(
            alpha_expr(1.0, 3.0, 0.5),
            "if(lt(t,1),0,if(lt(t,1+0.5),(t-1)/0.5,if(lt(t,3-0.5),1,if(lt(t,3),(3-t)/0.5,0))))"
        );
        // no ramp: a hard on/off window
        assert_eq!(alpha_expr(0.0, 2.0, 0.0), "if(between(t,0,2),1,0)");
        // the ramp can never eat the whole window
        assert_eq!(
            alpha_expr(0.0, 1.0, 9.0),
            "if(lt(t,0),0,if(lt(t,0+0.5),(t-0)/0.5,if(lt(t,1-0.5),1,if(lt(t,1),(1-t)/0.5,0))))"
        );
        // an empty window draws nothing
        assert_eq!(alpha_expr(2.0, 2.0, 0.5), "0");
        assert_eq!(alpha_expr(3.0, 2.0, 0.5), "0");
    }

    #[test]
    fn slide_moves_from_right_to_x() {
        assert_eq!(slide_x_expr(40, 1.0, 0.5, 100), "if(lt(t,1),140,if(lt(t,1+0.5),140-(t-1)/0.5*100,40))");
        assert_eq!(slide_x_expr(40, 1.0, 0.0, 100), "40");
        assert_eq!(slide_x_expr(40, 1.0, 0.5, 0), "40");
    }

    #[test]
    fn typewriter_reveals_one_prefix_per_character() {
        let spec = TextSpec { text: "abc".into(), start: 1.0, end: 4.0, cps: 2.0, x: 10, y: 20, font_size: 30, ..Default::default() };
        let f = typewriter(&spec);
        let parts: Vec<&str> = f.split("drawtext=").filter(|p| !p.is_empty()).collect();
        assert_eq!(parts.len(), 3, "one filter per character: {f}");
        assert!(parts[0].contains("text='a'") && parts[0].contains("gte(t,1)"));
        assert!(parts[1].contains("text='ab'") && parts[1].contains("gte(t,1.5)"));
        assert!(parts[2].contains("text='abc'") && parts[2].contains("gte(t,2)"));
        assert!(parts[2].contains("lt(t,4)"));
        // empty text or an empty window has nothing to draw
        assert_eq!(typewriter(&TextSpec::default()), "");
        assert_eq!(typewriter(&TextSpec { text: "x".into(), start: 2.0, end: 2.0, ..Default::default() }), "");
    }

    #[test]
    fn drawtext_dispatches_on_the_animation() {
        let base = TextSpec { text: "hi".into(), start: 1.0, end: 3.0, x: 5, y: 6, font_size: 24, color: "yellow".into(), ramp: 0.5, ..Default::default() };
        let fade = drawtext(&base);
        assert!(fade.starts_with("drawtext=text='hi':x=5:y=6:fontsize=24:fontcolor=yellow:alpha='"), "{fade}");
        assert!(fade.contains("enable='between(t,1,3)'"));

        let slide = drawtext(&TextSpec { anim: TextAnim::SlideLeft, ..base.clone() });
        assert!(slide.contains(":x='if(lt(t,1),53,"), "slides from x + 2 * font size: {slide}");

        let typed = drawtext(&TextSpec { anim: TextAnim::Typewriter, ..base.clone() });
        assert_eq!(typed.matches("drawtext=").count(), 2, "one per character: {typed}");

        // nothing to draw
        assert_eq!(drawtext(&TextSpec::default()), "");
        assert_eq!(drawtext(&TextSpec { text: "x".into(), start: 2.0, end: 1.0, ..Default::default() }), "");
    }

    #[test]
    fn the_chain_joins_the_overlays() {
        let a = TextSpec { text: "a".into(), start: 0.0, end: 1.0, ..Default::default() };
        let b = TextSpec { text: "b".into(), start: 1.0, end: 2.0, anim: TextAnim::Typewriter, ..Default::default() };
        let chain = drawtext_chain(&[a, b, TextSpec::default()]);
        assert_eq!(chain.matches("drawtext=").count(), 2);
        assert!(chain.contains("text='a'") && chain.contains("text='b'"));
        assert_eq!(drawtext_chain(&[]), "");
    }

    #[test]
    fn text_anim_serde_uses_kebab_case() {
        assert_eq!(serde_json::to_string(&TextAnim::Fade).unwrap(), "\"fade\"");
        assert_eq!(serde_json::to_string(&TextAnim::SlideLeft).unwrap(), "\"slide-left\"");
        assert_eq!(serde_json::to_string(&TextAnim::Typewriter).unwrap(), "\"typewriter\"");
        assert_eq!(serde_json::from_str::<TextAnim>("\"slide-left\"").unwrap(), TextAnim::SlideLeft);
        // the spec itself round-trips and fills missing fields from the defaults
        let spec = TextSpec { text: "x".into(), anim: TextAnim::Typewriter, ..Default::default() };
        assert_eq!(serde_json::from_str::<TextSpec>(&serde_json::to_string(&spec).unwrap()).unwrap(), spec);
        let partial: TextSpec = serde_json::from_str("{\"text\":\"y\"}").unwrap();
        assert_eq!(partial.font_size, 48);
        assert_eq!(partial.anim, TextAnim::Fade);
    }
}

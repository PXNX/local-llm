//! Small formatting helpers shared by the CLI and the GUI.

/// `1.5 GB`, `812 MB`, `3 KB` - decimal units, two significant decimals only when small.
pub fn human_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1000.0 && unit + 1 < UNITS.len() {
        value /= 1000.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else if value >= 100.0 {
        format!("{value:.0} {}", UNITS[unit])
    } else if value >= 10.0 {
        format!("{value:.1} {}", UNITS[unit])
    } else {
        format!("{value:.2} {}", UNITS[unit])
    }
}

/// `01:02:03` for hours, `02:03` below one hour, `00:07` below a minute.
pub fn timecode(secs: f64) -> String {
    let s = secs.max(0.0).round() as u64;
    if s >= 3600 {
        format!("{:02}:{:02}:{:02}", s / 3600, (s % 3600) / 60, s % 60)
    } else {
        format!("{:02}:{:02}", s / 60, s % 60)
    }
}

/// `HH:MM:SS`, the form ffmpeg and YouTube chapters use.
pub fn hms(secs: f64) -> String {
    let s = secs.max(0.0) as u64;
    format!("{:02}:{:02}:{:02}", s / 3600, (s % 3600) / 60, s % 60)
}

/// A filesystem-safe slug from a title.
pub fn slug(s: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in s.chars() {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    while out.ends_with('-') { out.pop(); }
    if out.is_empty() { "untitled".to_string() } else { out }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_are_decimal() {
        assert_eq!(human_bytes(999), "999 B");
        assert_eq!(human_bytes(1_000), "1.00 KB");
        assert_eq!(human_bytes(1_500_000), "1.50 MB");
        assert_eq!(human_bytes(2_500_000_000), "2.50 GB");
    }

    #[test]
    fn timecode_scales() {
        assert_eq!(timecode(7.0), "00:07");
        assert_eq!(timecode(123.0), "02:03");
        assert_eq!(timecode(3723.0), "01:02:03");
    }

    #[test]
    fn hms_is_fixed_width() {
        assert_eq!(hms(0.0), "00:00:00");
        assert_eq!(hms(3661.9), "01:01:01");
    }

    #[test]
    fn slug_is_safe() {
        assert_eq!(slug("Top 5: Cats & Dogs!"), "top-5-cats-dogs");
        assert_eq!(slug("   "), "untitled");
    }
}

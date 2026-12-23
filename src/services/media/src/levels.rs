//! Audio levels for the editor's meter bars: decode a short window with ffmpeg and fold it into
//! one RMS value per bar.

use std::path::Path;
use std::process::Command;

use local_llm_core::proc;

/// One RMS level (0..1, scaled to the loudest bar) per bar for `samples` (mono s16).
pub fn rms_bars(samples: &[i16], bars: usize) -> Vec<f32> {
    let bars = bars.max(1);
    if samples.is_empty() {
        return vec![0.0; bars];
    }
    let chunk = samples.len().div_ceil(bars);
    let mut out: Vec<f32> = (0..bars)
        .map(|b| {
            let slice = &samples[(b * chunk).min(samples.len())..((b + 1) * chunk).min(samples.len())];
            if slice.is_empty() {
                return 0.0;
            }
            let sum: f64 = slice.iter().map(|s| (*s as f64 / 32768.0).powi(2)).sum();
            (sum / slice.len() as f64).sqrt() as f32
        })
        .collect();
    // Normalise to the loudest bar so quiet recordings still fill the meter.
    let max = out.iter().cloned().fold(0.0f32, f32::max);
    if max > 0.0 {
        for v in &mut out {
            *v = (*v / max).clamp(0.0, 1.0);
        }
    }
    out
}

/// Decodes up to `seconds` of `path`'s audio and returns `bars` RMS levels.
pub fn levels(path: &Path, bars: usize, seconds: f64) -> Result<Vec<f32>, String> {
    let ff = proc::ffmpeg().ok_or("ffmpeg not found on PATH")?;
    if !path.is_file() {
        return Err(format!("not found: {}", path.display()));
    }
    let out = Command::new(ff)
        .args(["-v", "error", "-i"])
        .arg(path)
        .args(["-t", &seconds.max(0.1).to_string(), "-ac", "1", "-ar", "8000", "-f", "s16le", "-"])
        .output()
        .map_err(|e| format!("could not start ffmpeg: {e}"))?;
    if !out.status.success() {
        return Err(proc::tail(&String::from_utf8_lossy(&out.stderr), 500));
    }
    let samples: Vec<i16> = out
        .stdout
        .as_chunks::<2>()
        .0
        .iter()
        .map(|[lo, hi]| i16::from_le_bytes([*lo, *hi]))
        .collect();
    Ok(rms_bars(&samples, bars))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_and_short_inputs_still_fill_every_bar() {
        assert_eq!(rms_bars(&[], 4), vec![0.0; 4]);
        assert_eq!(rms_bars(&[1000], 4), vec![1.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn loud_half_is_high_and_silent_half_is_zero() {
        let mut samples = vec![10_000i16; 800];
        samples.extend(vec![0i16; 800]);
        let bars = rms_bars(&samples, 4);
        assert_eq!(bars.len(), 4);
        assert!(bars[0] > 0.99 && bars[1] > 0.99, "{bars:?}");
        assert_eq!(&bars[2..], &[0.0, 0.0]);
    }

    #[test]
    fn decodes_a_real_tone() {
        if proc::ffmpeg().is_none() {
            eprintln!("skipping: no ffmpeg");
            return;
        }
        let dir = std::env::temp_dir().join(format!("llm-levels-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let wav = dir.join("tone.wav");
        let ok = Command::new(proc::ffmpeg().unwrap())
            .args(["-v", "error", "-y", "-f", "lavfi", "-i", "sine=frequency=440:duration=2"])
            .arg(&wav)
            .status()
            .is_ok_and(|s| s.success());
        assert!(ok, "generated the tone");
        let bars = levels(&wav, 8, 1.0).unwrap();
        assert_eq!(bars.len(), 8);
        assert!(bars.iter().all(|v| *v > 0.8), "a full-scale tone is loud everywhere: {bars:?}");
        assert!(levels(&dir.join("missing.wav"), 8, 1.0).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn equal_chunks_are_normalised_to_the_loudest() {
        let samples: Vec<i16> = (0..800).map(|i| if i < 400 { 1000 } else { 2000 }).collect();
        let bars = rms_bars(&samples, 2);
        assert_eq!(bars, [0.5, 1.0]);
    }
}

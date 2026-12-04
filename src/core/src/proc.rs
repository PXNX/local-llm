//! Finding and running external programs (ffmpeg, ffprobe, ...).

use std::path::PathBuf;
use std::process::Command;

/// Looks `bin` up on `PATH` (also trying `.exe` on Windows).
pub fn which(bin: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let c = dir.join(bin);
        if c.is_file() { return Some(c); }
        #[cfg(windows)]
        {
            let e = dir.join(format!("{bin}.exe"));
            if e.is_file() { return Some(e); }
        }
    }
    None
}

pub fn ffmpeg() -> Option<PathBuf> {
    which("ffmpeg")
}

pub fn ffprobe() -> Option<PathBuf> {
    which("ffprobe")
}

/// Runs a command, returning stdout on success and the tail of stderr on failure.
pub fn run(cmd: &mut Command) -> Result<String, String> {
    let out = cmd.output().map_err(|e| format!("could not start {}: {e}", cmd.get_program().to_string_lossy()))?;
    if out.status.success() {
        return Ok(String::from_utf8_lossy(&out.stdout).to_string());
    }
    Err(tail(&String::from_utf8_lossy(&out.stderr), 2000))
}

/// The last `n` characters of a long log, so errors stay readable.
pub fn tail(s: &str, n: usize) -> String {
    let count = s.chars().count();
    if count <= n { return s.trim_end().to_string(); }
    s.chars().skip(count - n).collect::<String>().trim_start().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tail_keeps_the_end() {
        assert_eq!(tail("abcdef", 3), "def");
        assert_eq!(tail("abc", 10), "abc");
    }

    #[test]
    fn which_finds_something_common() {
        // cmd.exe exists on every Windows box; sh on the others.
        let probe = if cfg!(windows) { "cmd" } else { "sh" };
        assert!(which(probe).is_some());
    }
}

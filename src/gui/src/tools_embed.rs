//! The Rust workflow tools embedded in this exe (see build.rs), so one exe can do everything.
//!
//! When `local-llm-tools` was built before the GUI, its bytes are compiled in and extracted once
//! into the app data folder; `paths::tools_bin` then falls back to that copy.

include!(concat!(env!("OUT_DIR"), "/tools_embed.rs"));

/// Path of the extracted tools binary in the app data folder, writing it when missing or from
/// another build.
pub fn extracted() -> Option<std::path::PathBuf> {
    let dir = std::env::var_os("APPDATA").map(std::path::PathBuf::from)?.join("local-llm-gui").join("tools");
    extracted_into(&dir)
}

/// The extraction itself, split out so a test can use its own folder.
pub fn extracted_into(dir: &std::path::Path) -> Option<std::path::PathBuf> {
    let bytes = EMBEDDED_TOOLS?;
    let name = if cfg!(windows) { "local-llm-tools.exe" } else { "local-llm-tools" };
    let file = dir.join(name);
    if std::fs::metadata(&file).map(|m| m.len()).ok() == Some(bytes.len() as u64) {
        return Some(file);
    }
    std::fs::create_dir_all(dir).ok()?;
    std::fs::write(&file, bytes).ok()?;
    Some(file)
}

#[cfg(test)]
mod tests {
    #[test]
    fn extraction_writes_the_binary_once() {
        let dir = std::env::temp_dir().join(format!("llm-tools-embed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        match super::EMBEDDED_TOOLS {
            Some(bytes) => {
                let file = super::extracted_into(&dir).expect("extracted");
                assert_eq!(std::fs::read(&file).unwrap(), bytes);
                // a second call reuses the file
                let again = super::extracted_into(&dir).expect("cached");
                assert_eq!(file, again);
            }
            None => assert!(super::extracted_into(&dir).is_none()),
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_embedded_tools_are_a_pe_or_nothing() {
        // Built by itself (without the tools first) this is None - that is fine, the GUI then
        // falls back to a tools binary next to it or to Python.
        if let Some(bytes) = super::EMBEDDED_TOOLS {
            assert!(bytes.len() > 100_000, "a real binary, not a stub");
            assert_eq!(&bytes[..2], b"MZ", "a Windows executable");
        }
    }
}

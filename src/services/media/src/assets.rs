//! Scan assets, tag them, hash for duplicates and write JSON/CSV/Markdown manifests.

use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::Serialize;
use sha2::{Digest, Sha256};
use walkdir::WalkDir;

#[derive(Debug, Clone)]
pub struct Options {
    pub scan_dirs: Vec<PathBuf>,
    pub out: Option<PathBuf>,
    /// Only these extensions (`.mp4`, `mp4`); empty = all files.
    pub exts: Vec<String>,
    /// 0 = no limit.
    pub limit: usize,
    pub hash: bool,
    pub hash_limit_mb: u64,
}

impl Default for Options {
    fn default() -> Self {
        Self { scan_dirs: Vec::new(), out: None, exts: Vec::new(), limit: 0, hash: false, hash_limit_mb: 512 }
    }
}

#[derive(Serialize)]
pub struct Manifest {
    pub count: usize,
    pub total_bytes: u64,
    pub duplicate_groups: usize,
    pub items: Vec<Item>,
}

#[derive(Serialize, Clone)]
pub struct Item {
    pub path: String,
    pub name: String,
    pub ext: String,
    pub size: u64,
    pub mtime: i64,
    pub tags: Vec<String>,
    pub sha256: Option<String>,
}

pub fn norm_ext(e: &str) -> String {
    let e = e.trim().to_lowercase();
    if e.is_empty() { return String::new(); }
    if e.starts_with('.') { e } else { format!(".{e}") }
}

pub fn hash_file(p: &Path, limit_mb: u64) -> Result<Option<String>, String> {
    let md = std::fs::metadata(p).map_err(|e| e.to_string())?;
    if md.len() > limit_mb * 1024 * 1024 { return Ok(None); }
    let mut f = std::fs::File::open(p).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 8192];
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 { break; }
        hasher.update(&buf[..n]);
    }
    Ok(Some(hasher.finalize().iter().map(|b| format!("{b:02x}")).collect()))
}

pub fn infer_tags(p: &Path, ext: &str) -> Vec<String> {
    let mut tags = Vec::new();
    let name = p.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
    match ext {
        ".mp4" | ".mov" | ".mkv" | ".webm" | ".avi" => tags.push("video".into()),
        ".mp3" | ".wav" | ".flac" | ".m4a" | ".aac" | ".ogg" => tags.push("audio".into()),
        ".png" | ".jpg" | ".jpeg" | ".webp" | ".gif" | ".bmp" | ".svg" => tags.push("image".into()),
        ".srt" | ".vtt" => tags.push("captions".into()),
        ".json" => tags.push("json".into()),
        _ => {}
    }
    for k in ["thumb", "thumbnail", "storyboard", "contact_sheet", "qa_report", "mix", "caption", "brand", "character", "scene", "render", "gallery", "chapter", "compare", "slideshow"] {
        if name.contains(k) { tags.push(k.into()); }
    }
    tags.sort();
    tags.dedup();
    tags
}

pub fn count_dupes(items: &[Item]) -> usize {
    let mut by: HashMap<&str, usize> = HashMap::new();
    for i in items {
        if let Some(h) = &i.sha256 { *by.entry(h.as_str()).or_default() += 1; }
    }
    by.values().filter(|v| **v > 1).count()
}

fn csv(v: &str) -> String {
    if v.contains([',', '"', '\n']) { format!("\"{}\"", v.replace('"', "\"\"")) } else { v.to_string() }
}

fn write_csv(path: &Path, items: &[Item]) -> Result<(), String> {
    let mut s = String::from("path,name,ext,size,mtime,tags,sha256\n");
    for i in items {
        let tags = i.tags.join(";");
        s.push_str(&format!(
            "{},{},{},{},{},{},{}\n",
            csv(&i.path), csv(&i.name), csv(&i.ext), i.size, i.mtime, csv(&tags), csv(i.sha256.as_deref().unwrap_or(""))
        ));
    }
    std::fs::write(path, s).map_err(|e| e.to_string())
}

fn write_md(path: &Path, m: &Manifest) -> Result<(), String> {
    let md = format!(
        "# Asset Manifest\n\n- Files: {}\n- Total bytes: {}\n- Total size: {}\n- Duplicate groups: {}\n",
        m.count, m.total_bytes, local_llm_core::util::human_bytes(m.total_bytes), m.duplicate_groups
    );
    std::fs::write(path, md).map_err(|e| e.to_string())
}

/// Writes `assets_manifest.json/.csv/.md`; returns the JSON path.
pub fn run(o: &Options) -> Result<PathBuf, String> {
    let dirs = if o.scan_dirs.is_empty() {
        vec![std::env::current_dir().map_err(|e| e.to_string())?]
    } else {
        o.scan_dirs.clone()
    };
    let exts: HashSet<String> = o.exts.iter().map(|e| norm_ext(e)).filter(|e| !e.is_empty()).collect();
    let mut items = Vec::new();
    'outer: for dir in &dirs {
        if !dir.exists() { return Err(format!("missing scan dir: {}", dir.display())); }
        for e in WalkDir::new(dir).into_iter().filter_map(|e| e.ok()) {
            if !e.file_type().is_file() { continue; }
            let p = e.path();
            let ext = p.extension().and_then(|s| s.to_str()).map(|s| format!(".{}", s.to_lowercase())).unwrap_or_default();
            if !exts.is_empty() && !exts.contains(&ext) { continue; }
            let md = match std::fs::metadata(p) { Ok(m) => m, Err(_) => continue };
            let size = md.len();
            let mtime = md.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs() as i64).unwrap_or(0);
            let sha256 = if o.hash { hash_file(p, o.hash_limit_mb).ok().flatten() } else { None };
            let tags = infer_tags(p, &ext);
            items.push(Item {
                path: p.display().to_string(),
                name: p.file_name().unwrap_or_default().to_string_lossy().to_string(),
                ext,
                size,
                mtime,
                tags,
                sha256,
            });
            if o.limit > 0 && items.len() >= o.limit { break 'outer; }
        }
    }
    let total_bytes = items.iter().map(|i| i.size).sum();
    let duplicate_groups = count_dupes(&items);
    let manifest = Manifest { count: items.len(), total_bytes, duplicate_groups, items };
    let out_dir = super::out_dir(o.out.clone(), "workflows/assets");
    super::ensure_dir(&out_dir)?;
    let json_path = out_dir.join("assets_manifest.json");
    super::write_json(&json_path, &manifest)?;
    write_csv(&out_dir.join("assets_manifest.csv"), &manifest.items)?;
    write_md(&out_dir.join("assets_manifest.md"), &manifest)?;
    Ok(json_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ext_normalisation() {
        assert_eq!(norm_ext("mp4"), ".mp4");
        assert_eq!(norm_ext(".JPG"), ".jpg");
        assert_eq!(norm_ext("  .PNG  "), ".png");
        assert_eq!(norm_ext(""), "");
    }

    #[test]
    fn tags_from_name_and_ext() {
        let tags = infer_tags(Path::new("video_thumb.mp4"), ".mp4");
        assert!(tags.contains(&"video".to_string()));
        assert!(tags.contains(&"thumb".to_string()));
        assert!(infer_tags(Path::new("data.json"), ".json").contains(&"json".to_string()));
    }

    #[test]
    fn csv_escapes() {
        assert_eq!(csv("a,b"), "\"a,b\"");
        assert_eq!(csv("a\"b"), "\"a\"\"b\"");
        assert_eq!(csv("plain"), "plain");
    }

    #[test]
    fn dupes_count_groups() {
        let items = vec![
            Item { path: "a".into(), name: "a".into(), ext: ".x".into(), size: 1, mtime: 0, tags: vec![], sha256: Some("h1".into()) },
            Item { path: "b".into(), name: "b".into(), ext: ".x".into(), size: 1, mtime: 0, tags: vec![], sha256: Some("h1".into()) },
            Item { path: "c".into(), name: "c".into(), ext: ".x".into(), size: 1, mtime: 0, tags: vec![], sha256: Some("h2".into()) },
        ];
        assert_eq!(count_dupes(&items), 1);
    }

    #[test]
    fn hash_respects_limit() {
        let td = tempfile::tempdir().unwrap();
        let p = td.path().join("x.bin");
        std::fs::write(&p, b"hello").unwrap();
        assert_eq!(hash_file(&p, 1).unwrap().unwrap().len(), 64);
        assert!(hash_file(&p, 0).unwrap().is_none());
    }
}

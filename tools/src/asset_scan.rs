use clap::Args as ClapArgs;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(ClapArgs, Debug, Clone)]
pub struct Args {
    #[arg(long = "scan-dir")]
    pub scan_dirs: Vec<PathBuf>,
    #[arg(long)]
    pub out: Option<PathBuf>,
    #[arg(long = "ext")]
    pub exts: Vec<String>,
    #[arg(long, default_value_t = 0)]
    pub limit: usize,
    #[arg(long, default_value_t = false)]
    pub hash: bool,
    #[arg(long = "hash-limit-mb", default_value_t = 512)]
    pub hash_limit_mb: u64,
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

pub fn run(args: Args) -> i32 {
    match run_inner(args) {
        Ok(out) => { println!("[assets] wrote {}", out.display()); 0 }
        Err(e) => { eprintln!("[assets] ERROR: {e}"); 1 }
    }
}

fn run_inner(args: Args) -> Result<PathBuf, String> {
    let scan_dirs = if args.scan_dirs.is_empty() { vec![std::env::current_dir().map_err(|e| e.to_string())?] } else { args.scan_dirs };
    let exts: std::collections::HashSet<String> = args.exts.iter().map(|e| norm_ext(e)).filter(|e| !e.is_empty()).collect();
    let mut items = Vec::new();
    for dir in &scan_dirs {
        if !dir.exists() { return Err(format!("missing scan dir: {}", dir.display())); }
        for e in WalkDir::new(dir).into_iter().filter_map(|e| e.ok()) {
            if !e.file_type().is_file() { continue; }
            let p = e.path();
            let ext = p.extension().and_then(|s| s.to_str()).map(|s| format!(".{}", s.to_lowercase())).unwrap_or_default();
            if !exts.is_empty() && !exts.contains(&ext) { continue; }
            let md = match fs::metadata(p) { Ok(m) => m, Err(_) => continue };
            let size = md.len();
            let mtime = md.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs() as i64).unwrap_or(0);
            let sha256 = if args.hash { hash_file(p, args.hash_limit_mb).ok().flatten() } else { None };
            let tags = infer_tags(p, &ext);
            items.push(Item { path: p.display().to_string(), name: p.file_name().unwrap_or_default().to_string_lossy().to_string(), ext, size, mtime, tags, sha256 });
            if args.limit > 0 && items.len() >= args.limit { break; }
        }
        if args.limit > 0 && items.len() >= args.limit { break; }
    }
    let total_bytes = items.iter().map(|i| i.size).sum();
    let duplicate_groups = count_dupes(&items);
    let manifest = Manifest { count: items.len(), total_bytes, duplicate_groups, items };
    let out_dir = args.out.unwrap_or_else(|| PathBuf::from("assets").join("out"));
    fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;
    let json_path = out_dir.join("assets_manifest.json");
    fs::write(&json_path, serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    write_csv(&out_dir.join("assets_manifest.csv"), &manifest.items)?;
    write_md(&out_dir.join("assets_manifest.md"), &manifest)?;
    Ok(json_path)
}

fn norm_ext(e: &str) -> String {
    let e = e.trim().to_lowercase();
    if e.is_empty() { return String::new(); }
    if e.starts_with('.') { e } else { format!(".{e}") }
}

fn hash_file(p: &Path, limit_mb: u64) -> Result<Option<String>, String> {
    let md = fs::metadata(p).map_err(|e| e.to_string())?;
    if md.len() > limit_mb * 1024 * 1024 { return Ok(None); }
    let mut f = fs::File::open(p).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 8192];
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 { break; }
        hasher.update(&buf[..n]);
    }
    let out = hasher.finalize();
    Ok(Some(out.iter().map(|b| format!("{b:02x}")).collect::<String>()))
}

fn infer_tags(p: &Path, ext: &str) -> Vec<String> {
    let mut tags = Vec::new();
    let name = p.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
    match ext {
        ".mp4"|".mov"|".mkv"|".webm"|".avi" => tags.push("video".into()),
        ".mp3"|".wav"|".flac"|".m4a"|".aac"|".ogg" => tags.push("audio".into()),
        ".png"|".jpg"|".jpeg"|".webp"|".gif"|".bmp"|".svg" => tags.push("image".into()),
        ".srt"|".vtt" => tags.push("captions".into()),
        ".json" => tags.push("json".into()),
        _ => {}
    }
    for k in ["thumb","thumbnail","storyboard","contact_sheet","qa_report","mix","caption","brand","character","scene","render","gallery","chapter","compare","slideshow"] {
        if name.contains(k) { tags.push(k.into()); }
    }
    tags.sort(); tags.dedup();
    tags
}

fn count_dupes(items: &[Item]) -> usize {
    let mut by: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for i in items {
        if let Some(h) = &i.sha256 { *by.entry(h.clone()).or_default() += 1; }
    }
    by.values().filter(|v| **v > 1).count()
}

fn write_csv(path: &Path, items: &[Item]) -> Result<(), String> {
    let mut s = String::from("path,name,ext,size,mtime,tags,sha256\n");
    for i in items {
        let tags = i.tags.join(";");
        s.push_str(&format!("{},{},{},{},{},{},{}\n", csv(i.path.as_str()), csv(i.name.as_str()), csv(i.ext.as_str()), i.size, i.mtime, csv(&tags), csv(i.sha256.as_deref().unwrap_or(""))));
    }
    fs::write(path, s).map_err(|e| e.to_string())
}

fn csv(v: &str) -> String {
    if v.contains([',','"','\n']) { format!("\"{}\"", v.replace('"', "\"\"")) } else { v.to_string() }
}

fn write_md(path: &Path, m: &Manifest) -> Result<(), String> {
    let md = format!("# Asset Manifest\n\n- Files: {}\n- Total bytes: {}\n- Duplicate groups: {}\n", m.count, m.total_bytes, m.duplicate_groups);
    fs::write(path, md).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    #[test]
    fn norm_ext_works() {
        assert_eq!(norm_ext("mp4"), ".mp4");
        assert_eq!(norm_ext(".JPG"), ".jpg");
        assert_eq!(norm_ext(""), "");
        assert_eq!(norm_ext("  .PNG  "), ".png");
    }
    #[test]
    fn infer_tags_basic() {
        let tags = infer_tags(Path::new("video_thumb.mp4"), ".mp4");
        assert!(tags.contains(&"video".to_string()));
        assert!(tags.contains(&"thumb".to_string()));
    }
    #[test]
    fn infer_tags_audio_json() {
        assert!(infer_tags(Path::new("song.mp3"), ".mp3").contains(&"audio".to_string()));
        assert!(infer_tags(Path::new("data.json"), ".json").contains(&"json".to_string()));
    }
    #[test]
    fn csv_escapes() {
        assert_eq!(csv("a,b"), "\"a,b\"");
        assert_eq!(csv("plain"), "plain");
        assert_eq!(csv("a\"b"), "\"a\"\"b\"");
    }
    #[test]
    fn count_dupes_works() {
        let items = vec![
            Item { path: "a".into(), name: "a".into(), ext: String::from(".xyz"), size: 1, mtime: 0, tags: vec![], sha256: Some("h1".into()) },
            Item { path: "b".into(), name: "b".into(), ext: String::from(".xyz"), size: 1, mtime: 0, tags: vec![], sha256: Some("h1".into()) },
            Item { path: "c".into(), name: "c".into(), ext: String::from(".xyz"), size: 1, mtime: 0, tags: vec![], sha256: Some("h2".into()) },
        ];
        assert_eq!(count_dupes(&items), 1);
    }
    #[test]
    fn hash_file_small() {
        let td = tempfile::tempdir().unwrap();
        let p = td.path().join(String::from("x.xyz"));
        fs::write(&p, b"hello").unwrap();
        let h = hash_file(&p, 1).unwrap().unwrap();
        assert_eq!(h.len(), 64);
    }
    #[test]
    fn hash_file_limit_skips() {
        let td = tempfile::tempdir().unwrap();
        let p = td.path().join(String::from("x.xyz"));
        fs::write(&p, vec![0u8; 1024]).unwrap();
        let h = hash_file(&p, 0).unwrap();
        assert!(h.is_none());
    }
}

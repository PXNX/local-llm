//! Scan media folders and write an HTML contact sheet plus a JSON manifest.

use std::path::PathBuf;

use serde::Serialize;
use walkdir::WalkDir;

#[derive(Debug, Clone)]
pub struct Options {
    pub scan_dirs: Vec<PathBuf>,
    pub out: Option<PathBuf>,
    pub limit: usize,
    pub title: String,
}

impl Default for Options {
    fn default() -> Self {
        Self { scan_dirs: Vec::new(), out: None, limit: 200, title: "local-llm gallery".into() }
    }
}

#[derive(Serialize)]
struct Manifest { count: usize, items: Vec<Item> }
#[derive(Serialize)]
struct Item { path: String, name: String, ext: String, size: u64, kind: String }

/// `image`, `video`, `audio` or `other`.
pub fn kind_for(ext: &str) -> &'static str {
    match ext {
        ".png" | ".jpg" | ".jpeg" | ".webp" | ".gif" | ".bmp" | ".svg" => "image",
        ".mp4" | ".mov" | ".mkv" | ".webm" | ".avi" => "video",
        ".mp3" | ".wav" | ".flac" | ".m4a" | ".aac" | ".ogg" => "audio",
        _ => "other",
    }
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn render_html(title: &str, m: &Manifest) -> String {
    let mut cards = String::new();
    for it in &m.items {
        let p = it.path.replace('\\', "/");
        let src = format!("file:///{}", html_escape(&p));
        let media = match it.kind.as_str() {
            "image" => format!("<img src=\"{src}\" loading=\"lazy\"/>"),
            "video" => format!("<video src=\"{src}\" controls preload=\"metadata\"></video>"),
            "audio" => format!("<audio src=\"{src}\" controls preload=\"metadata\"></audio>"),
            _ => String::new(),
        };
        cards.push_str(&format!(
            "<div class=\"card\">{media}<div class=\"meta\"><b>{}</b><span>{} - {} bytes</span></div></div>\n",
            html_escape(&it.name),
            html_escape(&it.ext),
            it.size
        ));
    }
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><title>{t}</title><style>body{{font-family:system-ui;background:#111;color:#eee;margin:24px}}.grid{{display:grid;grid-template-columns:repeat(auto-fill,minmax(280px,1fr));gap:16px}}.card{{background:#1b1b1b;border-radius:12px;overflow:hidden;border:1px solid #333}}img,video{{width:100%;height:220px;object-fit:cover;background:#000}}audio{{width:100%;margin:8px 0}}.meta{{padding:10px 12px;display:flex;flex-direction:column;gap:4px}}.meta span{{color:#aaa;font-size:12px}}</style></head><body><h1>{t}</h1><p>{count} items</p><div class=\"grid\">{cards}</div></body></html>",
        t = html_escape(title),
        count = m.count,
    )
}

/// Writes `gallery_manifest.json` and `gallery.html`; returns the manifest path.
pub fn run(o: &Options) -> Result<PathBuf, String> {
    let dirs = if o.scan_dirs.is_empty() {
        vec![std::env::current_dir().map_err(|e| e.to_string())?]
    } else {
        o.scan_dirs.clone()
    };
    let limit = if o.limit == 0 { usize::MAX } else { o.limit };
    let mut items = Vec::new();
    'outer: for dir in &dirs {
        if !dir.exists() { return Err(format!("missing scan dir: {}", dir.display())); }
        for e in WalkDir::new(dir).into_iter().filter_map(|e| e.ok()) {
            if !e.file_type().is_file() { continue; }
            let p = e.path();
            let ext = p.extension().and_then(|s| s.to_str()).map(|s| format!(".{}", s.to_lowercase())).unwrap_or_default();
            let kind = kind_for(&ext);
            if kind == "other" { continue; }
            let size = std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);
            items.push(Item {
                path: p.display().to_string(),
                name: p.file_name().unwrap_or_default().to_string_lossy().to_string(),
                ext,
                size,
                kind: kind.to_string(),
            });
            if items.len() >= limit { break 'outer; }
        }
    }
    let manifest = Manifest { count: items.len(), items };
    let out_dir = super::out_dir(o.out.clone(), "workflows/gallery");
    super::ensure_dir(&out_dir)?;
    let json_path = out_dir.join("gallery_manifest.json");
    super::write_json(&json_path, &manifest)?;
    std::fs::write(out_dir.join("gallery.html"), render_html(&o.title, &manifest)).map_err(|e| e.to_string())?;
    Ok(json_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds() {
        assert_eq!(kind_for(".png"), "image");
        assert_eq!(kind_for(".mp4"), "video");
        assert_eq!(kind_for(".mp3"), "audio");
        assert_eq!(kind_for(".txt"), "other");
    }

    #[test]
    fn html_escapes() {
        assert_eq!(html_escape("<a&\""), "&lt;a&amp;&quot;");
    }

    #[test]
    fn html_has_title_and_cards() {
        let m = Manifest {
            count: 2,
            items: vec![
                Item { path: "C:/tmp/a.png".into(), name: "a.png".into(), ext: ".png".into(), size: 10, kind: "image".into() },
                Item { path: "C:/tmp/v.mp4".into(), name: "v.mp4".into(), ext: ".mp4".into(), size: 10, kind: "video".into() },
            ],
        };
        let h = render_html("My Gallery", &m);
        assert!(h.contains("My Gallery"));
        assert!(h.contains("2 items"));
        assert!(h.contains("<img"));
        assert!(h.contains("<video"));
    }
}

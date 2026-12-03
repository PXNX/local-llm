use clap::Args as ClapArgs;
use serde::Serialize;
use std::fs;
use std::path::PathBuf;
use walkdir::WalkDir;

#[derive(ClapArgs, Debug, Clone)]
pub struct Args {
    #[arg(long = "scan-dir")]
    pub scan_dirs: Vec<PathBuf>,
    #[arg(long)]
    pub out: Option<PathBuf>,
    #[arg(long, default_value_t = 200)]
    pub limit: usize,
    #[arg(long, default_value = "local-llm gallery")]
    pub title: String,
}

#[derive(Serialize)]
struct Manifest { count: usize, items: Vec<Item> }
#[derive(Serialize)]
struct Item { path: String, name: String, ext: String, size: u64, kind: String }

pub fn run(args: Args) -> i32 {
    match run_inner(args) {
        Ok(p) => { println!("[gallery] wrote {}", p.display()); 0 }
        Err(e) => { eprintln!("[gallery] ERROR: {e}"); 1 }
    }
}

fn run_inner(args: Args) -> Result<PathBuf, String> {
    let dirs = if args.scan_dirs.is_empty() { vec![std::env::current_dir().map_err(|e|e.to_string())?] } else { args.scan_dirs };
    let mut items = Vec::new();
    for dir in &dirs {
        if !dir.exists() { return Err(format!("missing scan dir: {}", dir.display())); }
        for e in WalkDir::new(dir).into_iter().filter_map(|e| e.ok()) {
            if !e.file_type().is_file() { continue; }
            let p = e.path();
            let ext = p.extension().and_then(|s| s.to_str()).map(|s| format!(".{}", s.to_lowercase())).unwrap_or_default();
            let kind = kind_for(&ext);
            if kind == "other" { continue; }
            let md = fs::metadata(p).map_err(|e|e.to_string())?;
            items.push(Item { path: p.display().to_string(), name: p.file_name().unwrap_or_default().to_string_lossy().to_string(), ext, size: md.len(), kind: kind.to_string() });
            if items.len() >= args.limit { break; }
        }
        if items.len() >= args.limit { break; }
    }
    let manifest = Manifest { count: items.len(), items };
    let out_dir = args.out.unwrap_or_else(|| PathBuf::from("gallery").join("out"));
    fs::create_dir_all(&out_dir).map_err(|e|e.to_string())?;
    let json_path = out_dir.join("gallery_manifest.json");
    fs::write(&json_path, serde_json::to_string_pretty(&manifest).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    let html = render_html(&args.title, &manifest);
    fs::write(out_dir.join("gallery.html"), html).map_err(|e|e.to_string())?;
    Ok(json_path)
}

fn kind_for(ext: &str) -> &'static str {
    match ext {
        ".png"|".jpg"|".jpeg"|".webp"|".gif"|".bmp"|".svg" => "image",
        ".mp4"|".mov"|".mkv"|".webm"|".avi" => "video",
        ".mp3"|".wav"|".flac"|".m4a"|".aac"|".ogg" => "audio",
        _ => "other",
    }
}

fn render_html(title: &str, m: &Manifest) -> String {
    let mut cards = String::new();
    for it in &m.items {
        let p = it.path.replace('\\', "/");
        let src = format!("file:///{}", html_escape(&p));
        let media = match it.kind.as_str() {
            "image" => format!("<img src=\"{}\" loading=\"lazy\"/>", src),
            "video" => format!("<video src=\"{}\" controls preload=\"metadata\"></video>", src),
            "audio" => format!("<audio src=\"{}\" controls preload=\"metadata\"></audio>", src),
            _ => String::new(),
        };
        cards.push_str(&format!("<div class=\"card\">{media}<div class=\"meta\"><b>{}</b><span>{} - {} bytes</span></div></div>\n", html_escape(&it.name), html_escape(&it.ext), it.size));
    }
    format!("<!doctype html><html><head><meta charset=\"utf-8\"><title>{t}</title><style>body{{font-family:system-ui;background:#111;color:#eee;margin:24px}}.grid{{display:grid;grid-template-columns:repeat(auto-fill,minmax(280px,1fr));gap:16px}}.card{{background:#1b1b1b;border-radius:12px;overflow:hidden;border:1px solid #333}}img,video{{width:100%;height:220px;object-fit:cover;background:#000}}audio{{width:100%;margin:8px 0}}.meta{{padding:10px 12px;display:flex;flex-direction:column;gap:4px}}.meta span{{color:#aaa;font-size:12px}}</style></head><body><h1>{t}</h1><p>{count} items</p><div class=\"grid\">{cards}</div></body></html>", t=html_escape(title), count=m.count, cards=cards)
}

fn html_escape(s: &str) -> String {
    s.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;").replace('"',"&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kind_detects() {
        assert_eq!(kind_for(".png"), "image");
        assert_eq!(kind_for(".mp4"), "video");
        assert_eq!(kind_for(".mp3"), "audio");
        assert_eq!(kind_for(".txt"), "other");
    }
    #[test]
    fn html_escape_works() {
        assert_eq!(html_escape("<a&\""), "&lt;a&amp;&quot;");
    }
    #[test]
    fn render_html_contains_title_and_items() {
        let m = Manifest { count: 1, items: vec![Item { path: "C:/tmp/a.png".into(), name: "a.png".into(), ext: ".png".into(), size: 10, kind: "image".into() }] };
        let h = render_html("My Gallery", &m);
        assert!(h.contains("My Gallery"));
        assert!(h.contains("1 items"));
        assert!(h.contains("<img"));
        assert!(h.contains("a.png"));
    }
    #[test]
    fn render_html_video_audio() {
        let m = Manifest { count: 2, items: vec![
            Item { path: "C:/tmp/v.mp4".into(), name: "v.mp4".into(), ext: ".mp4".into(), size: 10, kind: "video".into() },
            Item { path: "C:/tmp/a.mp3".into(), name: "a.mp3".into(), ext: ".mp3".into(), size: 10, kind: "audio".into() },
        ]};
        let h = render_html("T", &m);
        assert!(h.contains("<video"));
        assert!(h.contains("<audio"));
    }
}

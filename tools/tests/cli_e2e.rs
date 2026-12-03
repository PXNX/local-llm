use std::fs;
use std::process::Command;

fn exe() -> String { env!("CARGO_BIN_EXE_local-llm-tools").to_string() }

#[test]
fn asset_scan_writes_manifest() {
    let td = tempfile::tempdir().unwrap();
    let src = td.path().join("src");
    fs::create_dir_all(&src).unwrap();
    fs::write(src.join("a.txt"), "hello").unwrap();
    fs::write(src.join("b.jpg"), "fake").unwrap();
    let out = td.path().join("out");
    let status = Command::new(exe()).args(["asset-scan","--scan-dir"]).arg(&src).args(["--out"]).arg(&out).status().unwrap();
    assert!(status.success());
    let manifest = out.join("assets_manifest.json");
    assert!(manifest.exists());
    let v: serde_json::Value = serde_json::from_str(&fs::read_to_string(manifest).unwrap()).unwrap();
    assert_eq!(v["count"].as_u64().unwrap(), 2);
}

#[test]
fn chapters_help_runs() {
    let status = Command::new(exe()).args(["chapters","--help"]).status().unwrap();
    assert!(status.success());
}


#[test]
fn gallery_writes_manifest_and_html() {
    let td = tempfile::tempdir().unwrap();
    let src = td.path().join("src");
    fs::create_dir_all(&src).unwrap();
    fs::write(src.join("a.png"), "fakepng").unwrap();
    fs::write(src.join("b.mp4"), "fake").unwrap();
    fs::write(src.join("c.txt"), "ignore").unwrap();
    let out = td.path().join("out");
    let status = Command::new(exe()).args(["gallery","--scan-dir"]).arg(&src).args(["--out"]).arg(&out).status().unwrap();
    assert!(status.success());
    let manifest = out.join("gallery_manifest.json");
    let html = out.join("gallery.html");
    assert!(manifest.exists());
    assert!(html.exists());
    let v: serde_json::Value = serde_json::from_str(&fs::read_to_string(manifest).unwrap()).unwrap();
    assert_eq!(v["count"].as_u64().unwrap(), 2);
    let h = fs::read_to_string(html).unwrap();
    assert!(h.contains("<img") || h.contains("<video"));
}

#[test]
fn media_qa_reports_missing_file() {
    let td = tempfile::tempdir().unwrap();
    let out = td.path().join("out");
    let status = Command::new(exe()).args(["media-qa","--input","C:/definitely/not/here.mp4","--out"]).arg(&out).status().unwrap();
    // returns 1 for issues
    assert!(!status.success());
    let report = out.join("qa_report.json");
    assert!(report.exists());
    let v: serde_json::Value = serde_json::from_str(&fs::read_to_string(report).unwrap()).unwrap();
    assert_eq!(v["ok"].as_bool().unwrap(), false);
}

#[test]
fn asset_scan_limit_and_ext() {
    let td = tempfile::tempdir().unwrap();
    let src = td.path().join("src");
    fs::create_dir_all(&src).unwrap();
    fs::write(src.join("a.png"), "1").unwrap();
    fs::write(src.join("b.jpg"), "2").unwrap();
    fs::write(src.join("c.txt"), "3").unwrap();
    let out = td.path().join("out");
    let status = Command::new(exe()).args(["asset-scan","--scan-dir"]).arg(&src).args(["--ext",".png","--out"]).arg(&out).status().unwrap();
    assert!(status.success());
    let v: serde_json::Value = serde_json::from_str(&fs::read_to_string(out.join("assets_manifest.json")).unwrap()).unwrap();
    assert_eq!(v["count"].as_u64().unwrap(), 1);
}

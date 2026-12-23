//! End-to-end tests for the report and manifest workflows: slideshow, QA, chapters, gallery and
//! asset scan.

mod common;

use local_llm_media::{assets, chapters, gallery, qa, slideshow};

#[test]
fn slideshow_from_images_with_music() {
    if !common::ffmpeg_ready() {
        return;
    }
    let td = common::temp_dir("slideshow");
    let images = td.path().join("images");
    std::fs::create_dir_all(&images).unwrap();
    common::image(&images, "01-red.png", "red");
    common::image(&images, "02-green.png", "green");
    common::image(&images, "03-blue.png", "blue");
    let music = common::tone(td.path(), "music.wav", 3.0, 220);
    let out_dir = td.path().join("out");

    let out = slideshow::run(&slideshow::Options {
        inputs: vec![images],
        audio: music.display().to_string(),
        duration: 0.5,
        fps: 10,
        width: 320,
        height: 180,
        fit: "contain".into(),
        out: Some(out_dir.clone()),
    })
    .expect("slideshow");

    common::assert_output(&out);
    // Three images at 0.5 s each.
    common::assert_duration(&out, 1.5, 0.7);
    assert_eq!(common::dimensions(&out), (320, 180));
    assert!(common::has_audio(&out), "the music should be muxed in");
    assert!(out_dir.join("slideshow.json").is_file());
}

#[test]
fn qa_reports_a_good_clip() {
    if !common::ffmpeg_ready() {
        return;
    }
    let td = common::temp_dir("qa-good");
    let input = common::clip(td.path(), "src.mp4", 1.0, true);
    let out_dir = td.path().join("report");
    let (json_path, ok) = qa::run(&qa::Options { inputs: vec![input], out: Some(out_dir.clone()), strict: false }).expect("qa");

    assert!(ok, "a clip with video, audio and a duration should pass");
    assert!(out_dir.join("qa_report.md").is_file());
    let report = common::json(&json_path);
    assert_eq!(report["ok"], true);
    let checks = report["files"][0]["checks"].as_array().unwrap();
    let resolution = checks.iter().find(|c| c["name"] == "resolution").expect("resolution check");
    assert_eq!(resolution["detail"], "160x120");
    assert!(checks.iter().all(|c| c["status"] != "fail"));
}

#[test]
fn qa_strict_mode_turns_warnings_into_a_failure() {
    if !common::ffmpeg_ready() {
        return;
    }
    let td = common::temp_dir("qa-strict");
    let input = common::clip(td.path(), "silent.mp4", 0.5, false);
    let out_dir = td.path().join("report");
    let (json_path, ok) = qa::run(&qa::Options { inputs: vec![input], out: Some(out_dir), strict: true }).expect("qa strict");

    assert!(!ok, "strict mode should flag the missing audio stream");
    let report = common::json(&json_path);
    assert_eq!(report["ok"], false);
}

#[test]
fn qa_flags_a_missing_file() {
    let td = common::temp_dir("qa-missing");
    let out_dir = td.path().join("report");
    let (json_path, ok) = qa::run(&qa::Options {
        inputs: vec![td.path().join("does-not-exist.mp4")],
        out: Some(out_dir),
        strict: false,
    })
    .expect("qa missing");

    assert!(!ok);
    let report = common::json(&json_path);
    assert_eq!(report["files"][0]["checks"][0]["status"], "fail");
}

#[test]
fn chapters_writes_json_and_youtube_text() {
    if !common::ffmpeg_ready() {
        return;
    }
    let td = common::temp_dir("chapters");
    let input = common::clip(td.path(), "src.mp4", 2.0, true);
    let out_dir = td.path().join("out");
    let json_path = chapters::run(&chapters::Options {
        input,
        scene_threshold: 0.3,
        silence_noise: "-30dB".into(),
        silence_min: 0.3,
        min_chapter: 0.5,
        out: Some(out_dir.clone()),
    })
    .expect("chapters");

    common::assert_output(&json_path);
    let doc = common::json(&json_path);
    assert!(doc["duration"].as_f64().unwrap() > 1.0);
    let list = doc["chapters"].as_array().unwrap();
    assert!(!list.is_empty(), "there is always at least chapter 1");
    assert_eq!(list[0]["start"].as_f64().unwrap(), 0.0);
    assert!(doc["scenes"].is_array());

    let youtube = std::fs::read_to_string(out_dir.join("src.youtube_chapters.txt")).unwrap();
    assert!(youtube.contains("00:00:00 Chapter 1"), "{youtube}");
}

#[test]
fn gallery_writes_html_and_manifest() {
    if !common::ffmpeg_ready() {
        return;
    }
    let td = common::temp_dir("gallery");
    let src = td.path().join("assets");
    std::fs::create_dir_all(&src).unwrap();
    common::image(&src, "a.png", "red");
    common::image(&src, "b.jpg", "green");
    common::clip(&src, "c.mp4", 0.5, false);
    std::fs::write(src.join("notes.txt"), "not media").unwrap();
    let out_dir = td.path().join("out");

    let manifest_path = gallery::run(&gallery::Options {
        scan_dirs: vec![src],
        out: Some(out_dir.clone()),
        limit: 100,
        title: "E2E Gallery".into(),
    })
    .expect("gallery");

    let manifest = common::json(&manifest_path);
    assert_eq!(manifest["count"], 3, "the .txt file is not media");
    let kinds: Vec<&str> = manifest["items"].as_array().unwrap().iter().map(|i| i["kind"].as_str().unwrap()).collect();
    assert!(kinds.contains(&"image") && kinds.contains(&"video"));

    let html = std::fs::read_to_string(out_dir.join("gallery.html")).unwrap();
    assert!(html.contains("E2E Gallery"));
    assert!(html.contains("3 items"));
    assert!(html.contains("<img") && html.contains("<video"));
}

#[test]
fn assets_manifest_counts_filters_and_hashes() {
    if !common::ffmpeg_ready() {
        return;
    }
    let td = common::temp_dir("assets");
    let src = td.path().join("assets");
    std::fs::create_dir_all(&src).unwrap();
    let a = common::image(&src, "a.png", "red");
    std::fs::copy(&a, src.join("a-copy.png")).unwrap();
    common::clip(&src, "b.mp4", 0.5, false);
    std::fs::write(src.join("notes.txt"), "not an asset").unwrap();
    let out_dir = td.path().join("out");

    let manifest_path = assets::run(&assets::Options {
        scan_dirs: vec![src],
        out: Some(out_dir.clone()),
        exts: vec!["png".into(), "mp4".into()],
        limit: 0,
        hash: true,
        hash_limit_mb: 16,
    })
    .expect("assets");

    let manifest = common::json(&manifest_path);
    assert_eq!(manifest["count"], 3, "two png and one mp4, the txt is filtered out");
    assert_eq!(manifest["duplicate_groups"], 1, "the copied png is a duplicate");
    assert!(manifest["total_bytes"].as_u64().unwrap() > 0);
    for item in manifest["items"].as_array().unwrap() {
        assert!(item["sha256"].is_string(), "hash=true should hash every small file");
        assert!(!item["tags"].as_array().unwrap().is_empty());
    }
    assert!(out_dir.join("assets_manifest.csv").is_file());
    assert!(out_dir.join("assets_manifest.md").is_file());
}

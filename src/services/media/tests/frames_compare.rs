//! End-to-end tests for the frame workflows: extract and compare.

mod common;

use local_llm_media::{compare, extract};

#[test]
fn extract_fps_mode_writes_frames_and_sidecar() {
    if !common::ffmpeg_ready() {
        return;
    }
    let td = common::temp_dir("extract-fps");
    let input = common::clip(td.path(), "src.mp4", 2.0, false);
    let out_dir = td.path().join("out");
    let frames_dir = extract::run(&extract::Options {
        input,
        mode: "fps".into(),
        fps: 5.0,
        max_frames: 50,
        out: Some(out_dir.clone()),
        ..Default::default()
    })
    .expect("extract fps");

    assert_eq!(frames_dir, out_dir.join("frames"));
    let count = common::count_ext(&frames_dir, "jpg");
    // 2 s at 5 fps: about ten frames, ffmpeg may drop or add one.
    assert!((5..=11).contains(&count), "expected ~10 frames, got {count}");

    let sidecar = common::json(&out_dir.join("extract.json"));
    assert_eq!(sidecar["count"].as_u64().unwrap() as usize, count);
    assert_eq!(sidecar["frames"].as_array().unwrap().len(), count);
}

#[test]
fn extract_scene_mode_selects_frames_across_cuts() {
    if !common::ffmpeg_ready() {
        return;
    }
    let td = common::temp_dir("extract-scene");
    // Two solid colour segments: exactly one hard cut the scene detector should find.
    let input = td.path().join("scenes.mp4");
    common::ffmpeg([
        "-f", "lavfi", "-i", "color=c=red:s=160x120:r=15:d=0.7",
        "-f", "lavfi", "-i", "color=c=blue:s=160x120:r=15:d=0.7",
        "-filter_complex", "[0:v][1:v]concat=n=2:v=1:a=0",
        "-c:v", "libx264", "-preset", "ultrafast", "-pix_fmt", "yuv420p",
        input.to_str().unwrap(),
    ]);
    let out_dir = td.path().join("out");
    let frames_dir = extract::run(&extract::Options {
        input,
        mode: "scene".into(),
        scene_threshold: 0.2,
        out: Some(out_dir.clone()),
        ..Default::default()
    })
    .expect("extract scene");

    let count = common::count_ext(&frames_dir, "jpg");
    assert!(count >= 1, "the cut should keep at least one frame, got {count}");
    assert!(count <= 5, "scene mode must not keep every frame, got {count}");
    assert_eq!(common::json(&out_dir.join("extract.json"))["count"].as_u64().unwrap() as usize, count);
}

#[test]
fn extract_contact_sheet_tiles_the_frames() {
    if !common::ffmpeg_ready() {
        return;
    }
    let td = common::temp_dir("extract-sheet");
    let input = common::clip(td.path(), "src.mp4", 2.0, false);
    let out_dir = td.path().join("out");
    extract::run(&extract::Options {
        input,
        mode: "fps".into(),
        fps: 2.0,
        contact_sheet: true,
        cols: 2,
        max_frames: 10,
        out: Some(out_dir.clone()),
        ..Default::default()
    })
    .expect("extract contact sheet");

    let sheet = out_dir.join("contact_sheet.jpg");
    common::assert_output(&sheet);
    let sidecar = common::json(&out_dir.join("extract.json"));
    assert!(sidecar["contact_sheet"].is_string(), "the sidecar should point at the sheet");
    // 2 s at 2 fps -> 4 frames -> a 2x2 tile.
    let (w, h) = common::dimensions(&sheet);
    assert!(w > 480 && h > 360, "sheet is {w}x{h}");
}

#[test]
fn compare_hstack_puts_two_videos_side_by_side() {
    if !common::ffmpeg_ready() {
        return;
    }
    if !common::drawtext_without_font_works() {
        eprintln!("skipping compare: ffmpeg drawtext cannot find a font on this machine (no fontconfig config)");
        return;
    }
    let td = common::temp_dir("compare-hstack");
    let a = common::clip(td.path(), "a.mp4", 1.0, true);
    let b = common::clip(td.path(), "b.mp4", 1.0, true);
    let out = compare::run(&compare::Options {
        a,
        b,
        mode: "hstack".into(),
        label_a: "Before".into(),
        label_b: "After".into(),
        audio: "a".into(),
        out: Some(td.path().join("out")),
    })
    .expect("compare hstack");

    common::assert_output(&out);
    // Both inputs are scaled to 960 wide (160x120 -> 960x720), then stacked horizontally.
    assert_eq!(common::dimensions(&out), (1920, 720));
    common::assert_duration(&out, 1.0, 0.3);
    assert!(common::has_audio(&out));
}

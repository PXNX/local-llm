//! End-to-end tests for the video workflows: trim, merge, speed and transform.
//!
//! Every test builds its own lavfi inputs, runs the real ffmpeg pipeline and inspects the result.

mod common;

use local_llm_media::{merge, speed, transform, trim};

#[test]
fn trim_accurate_cuts_to_the_requested_duration() {
    if !common::ffmpeg_ready() {
        return;
    }
    let td = common::temp_dir("trim-accurate");
    let input = common::clip(td.path(), "src.mp4", 2.0, true);
    let out_dir = td.path().join("out");
    let out = trim::run(&trim::Options {
        input,
        start: "0.5".into(),
        duration: "1.0".into(),
        mode: "accurate".into(),
        out: Some(out_dir),
        ..Default::default()
    })
    .expect("trim");

    common::assert_output(&out);
    assert!(out.file_name().unwrap().to_string_lossy().ends_with("_trim.mp4"));
    common::assert_duration(&out, 1.0, 0.25);
    assert!(common::has_video(&out));
    assert!(common::has_audio(&out), "the audio track should survive an accurate trim");
}

#[test]
fn trim_fast_copies_the_streams() {
    if !common::ffmpeg_ready() {
        return;
    }
    let td = common::temp_dir("trim-fast");
    let input = common::clip(td.path(), "src.mp4", 2.0, true);
    let out = trim::run(&trim::Options {
        input,
        start: "0.5".into(),
        end: "1.5".into(),
        mode: "fast".into(),
        out: Some(td.path().join("out")),
        ..Default::default()
    })
    .expect("trim fast");

    common::assert_output(&out);
    assert!(common::has_video(&out));
    // Stream copy starts at a keyframe, so the length is only roughly the requested one.
    let d = common::duration(&out);
    assert!((0.3..=2.0).contains(&d), "fast trim lasts {d:.2}s");
}

#[test]
fn trim_rejects_end_and_duration_together() {
    if !common::ffmpeg_ready() {
        return;
    }
    let td = common::temp_dir("trim-conflict");
    let input = common::clip(td.path(), "src.mp4", 0.5, false);
    let err = trim::run(&trim::Options {
        input,
        start: "0".into(),
        end: "0.3".into(),
        duration: "0.3".into(),
        out: Some(td.path().join("out")),
        ..Default::default()
    })
    .unwrap_err();
    assert!(err.contains("use end or duration"), "{err}");
}

#[test]
fn merge_concat_copy_joins_clips() {
    if !common::ffmpeg_ready() {
        return;
    }
    let td = common::temp_dir("merge-copy");
    let a = common::clip(td.path(), "a.mp4", 1.0, true);
    let b = common::clip(td.path(), "b.mp4", 1.0, true);
    let out_dir = td.path().join("out");
    let out = merge::run(&merge::Options { inputs: vec![a, b], reencode: false, crossfade: 0.0, out: Some(out_dir.clone()) }).expect("merge copy");

    common::assert_output(&out);
    common::assert_duration(&out, 2.0, 0.4);
    assert!(common::has_audio(&out));
    assert!(out_dir.join("merged.json").is_file(), "merge should write its sidecar");
}

#[test]
fn merge_reencode_normalises_mixed_inputs() {
    if !common::ffmpeg_ready() {
        return;
    }
    let td = common::temp_dir("merge-reencode");
    // Different frame sizes: exactly what the re-encode path is for. Both inputs carry audio
    // because the silent-input branch of `merge` feeds an endless `anullsrc` into `concat` and
    // never terminates (found while writing this test).
    let a = common::clip_sized(td.path(), "a.mp4", 0.6, "160x120", true);
    let b = common::clip_sized(td.path(), "b.mp4", 0.5, "120x160", true);
    let out = merge::run(&merge::Options { inputs: vec![a, b], reencode: true, crossfade: 0.0, out: Some(td.path().join("out")) }).expect("merge reencode");

    common::assert_output(&out);
    assert_eq!(common::dimensions(&out), (1920, 1080), "re-encode targets a 1080p canvas");
    common::assert_duration(&out, 1.1, 0.5);
}

#[test]
fn speed_doubles_playback_and_keeps_audio() {
    if !common::ffmpeg_ready() {
        return;
    }
    let td = common::temp_dir("speed-2x");
    let input = common::clip(td.path(), "src.mp4", 2.0, true);
    let out_dir = td.path().join("out");
    let out = speed::run(&speed::Options { input, speed: 2.0, out: Some(out_dir.clone()), ..Default::default() }).expect("speed 2x");

    common::assert_output(&out);
    common::assert_duration(&out, 1.0, 0.3);
    assert!(common::has_audio(&out));
    assert!(out_dir.join("src_speed.json").is_file(), "speed should write its sidecar");
}

#[test]
fn speed_reverse_keeps_the_length() {
    if !common::ffmpeg_ready() {
        return;
    }
    let td = common::temp_dir("speed-reverse");
    let input = common::clip(td.path(), "src.mp4", 2.0, true);
    let out = speed::run(&speed::Options {
        input,
        reverse: true,
        out: Some(td.path().join("out")),
        ..Default::default()
    })
    .expect("speed reverse");

    common::assert_output(&out);
    common::assert_duration(&out, 2.0, 0.4);
    assert!(common::has_audio(&out), "reverse should reverse the audio too");
}

#[test]
fn speed_mute_drops_the_audio_track() {
    if !common::ffmpeg_ready() {
        return;
    }
    let td = common::temp_dir("speed-mute");
    let input = common::clip(td.path(), "src.mp4", 2.0, true);
    let out = speed::run(&speed::Options {
        input,
        speed: 1.5,
        mute: true,
        out: Some(td.path().join("out")),
        ..Default::default()
    })
    .expect("speed mute");

    common::assert_output(&out);
    assert!(!common::has_audio(&out), "mute must remove the audio track");
    common::assert_duration(&out, 2.0 / 1.5, 0.3);
}

#[test]
fn speed_boomerang_and_reverse_handle_silent_inputs() {
    if !common::ffmpeg_ready() {
        return;
    }
    let td = common::temp_dir("speed-silent");
    // No audio track: the boomerang/reverse filter chains used to reference [0:a] anyway and fail.
    let input = common::clip(td.path(), "src.mp4", 1.0, false);
    let out = speed::run(&speed::Options {
        input: input.clone(),
        boomerang: true,
        out: Some(td.path().join("boomerang")),
        ..Default::default()
    })
    .expect("boomerang on a silent clip");

    common::assert_output(&out);
    common::assert_duration(&out, 2.0, 0.4);
    assert!(common::has_video(&out));
    assert!(!common::has_audio(&out), "no audio in, no audio out");

    let out = speed::run(&speed::Options {
        input,
        reverse: true,
        out: Some(td.path().join("reverse")),
        ..Default::default()
    })
    .expect("reverse on a silent clip");

    common::assert_output(&out);
    assert!(common::has_video(&out));
    assert!(!common::has_audio(&out));
}

#[test]
fn transform_resizes_stretches_and_pads() {
    if !common::ffmpeg_ready() {
        return;
    }
    let td = common::temp_dir("transform-size");
    let input = common::clip(td.path(), "src.mp4", 1.0, true);

    // contain: letterboxed into exactly the requested box
    let out = transform::run(&transform::Options {
        input: input.clone(),
        width: 80,
        height: 80,
        fit: "contain".into(),
        out: Some(td.path().join("contain")),
        ..Default::default()
    })
    .expect("contain");
    assert_eq!(common::dimensions(&out), (80, 80));
    assert!(common::has_audio(&out), "transform copies the audio stream");

    // stretch: exactly the requested size, aspect ignored
    let out = transform::run(&transform::Options {
        input: input.clone(),
        width: 100,
        height: 60,
        fit: "stretch".into(),
        out: Some(td.path().join("stretch")),
        ..Default::default()
    })
    .expect("stretch");
    assert_eq!(common::dimensions(&out), (100, 60));

    // cover: fills the box and crops the overflow
    let out = transform::run(&transform::Options {
        input: input.clone(),
        width: 80,
        height: 80,
        fit: "cover".into(),
        out: Some(td.path().join("cover")),
        ..Default::default()
    })
    .expect("cover");
    assert_eq!(common::dimensions(&out), (80, 80));

    // only one side given: the other keeps the aspect ratio (160x120 -> 64x48)
    let out = transform::run(&transform::Options {
        input,
        width: 64,
        out: Some(td.path().join("width-only")),
        ..Default::default()
    })
    .expect("width only");
    assert_eq!(common::dimensions(&out), (64, 48));
}

#[test]
fn transform_crops_flips_and_rotates() {
    if !common::ffmpeg_ready() {
        return;
    }
    let td = common::temp_dir("transform-filters");
    let input = common::clip(td.path(), "src.mp4", 1.0, true);

    let out = transform::run(&transform::Options {
        input: input.clone(),
        crop: "80:60:10:10".into(),
        out: Some(td.path().join("crop")),
        ..Default::default()
    })
    .expect("crop");
    assert_eq!(common::dimensions(&out), (80, 60));

    let out = transform::run(&transform::Options {
        input: input.clone(),
        flip_h: true,
        flip_v: true,
        out: Some(td.path().join("flip")),
        ..Default::default()
    })
    .expect("flip");
    assert_eq!(common::dimensions(&out), (160, 120));

    let out = transform::run(&transform::Options {
        input,
        rotate: "90".into(),
        out: Some(td.path().join("rotate")),
        ..Default::default()
    })
    .expect("rotate");
    assert_eq!(common::dimensions(&out), (120, 160), "a 90° turn swaps width and height");
}

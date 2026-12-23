//! End-to-end tests for the processing workflows: audio mix, adjust, overlay and social export.

mod common;

use local_llm_media::{adjust, audio, overlay, social};

#[test]
fn audio_mixes_music_sfx_and_loudnorm() {
    if !common::ffmpeg_ready() {
        return;
    }
    let td = common::temp_dir("audio-mix");
    let voice = common::tone(td.path(), "voice.wav", 2.0, 440);
    let music = common::tone(td.path(), "music.wav", 1.0, 220);
    let sfx = common::tone(td.path(), "sfx.wav", 0.3, 880);
    let out = td.path().join("out").join("mix.wav");

    let out = audio::run(&audio::Options {
        voice,
        music: Some(music),
        sfx: vec![sfx],
        out: Some(out),
        format: "wav".into(),
        music_volume: 0.3,
        duck: 6.0,
        fade_in: 0.2,
        fade_out: 0.2,
        loudnorm: true,
    })
    .expect("audio mix");

    common::assert_output(&out);
    // amix duration=first cuts the looped music to the voice length.
    common::assert_duration(&out, 2.0, 0.5);
    assert!(out.with_extension("json").is_file(), "audio mix should write its sidecar");
}

#[test]
fn adjust_applies_eq_fades_and_grayscale() {
    if !common::ffmpeg_ready() {
        return;
    }
    let td = common::temp_dir("adjust");
    let input = common::clip(td.path(), "src.mp4", 2.0, true);
    let out_dir = td.path().join("out");
    let out = adjust::run(&adjust::Options {
        input: input.clone(),
        brightness: 0.1,
        contrast: 1.2,
        saturation: 0.8,
        gamma: 1.1,
        vignette: true,
        fade_in: 0.2,
        fade_out: 0.3,
        out: Some(out_dir.clone()),
        ..Default::default()
    })
    .expect("adjust");

    common::assert_output(&out);
    common::assert_duration(&out, 2.0, 0.3);
    assert!(common::has_audio(&out), "audio fades keep the audio track");
    assert!(out_dir.join("src_adjust.json").is_file());

    let gray = adjust::run(&adjust::Options {
        input,
        grayscale: true,
        out: Some(td.path().join("gray")),
        ..Default::default()
    })
    .expect("grayscale");
    common::assert_output(&gray);
}

#[test]
fn overlay_draws_text_image_and_box() {
    if !common::ffmpeg_ready() {
        return;
    }
    let font = overlay::default_font();
    if font.is_none() && !common::drawtext_without_font_works() {
        eprintln!("skipping overlay text: no system font and no fontconfig on this machine");
        return;
    }
    let td = common::temp_dir("overlay");
    let input = common::clip(td.path(), "src.mp4", 2.0, true);
    let logo = common::image(td.path(), "logo.png", "yellow");
    let out_dir = td.path().join("out");

    let out = overlay::run(&overlay::Options {
        input,
        text: "E2E overlay".into(),
        text_box: true,
        image: Some(logo),
        image_scale: 0.5,
        image_opacity: 0.8,
        font,
        out: Some(out_dir.clone()),
        ..Default::default()
    })
    .expect("overlay");

    common::assert_output(&out);
    common::assert_duration(&out, 2.0, 0.3);
    assert!(out_dir.join("src_overlay_text.txt").is_file(), "the text is written to a file");
    assert_eq!(std::fs::read_to_string(out_dir.join("src_overlay_text.txt")).unwrap(), "E2E overlay");
    assert!(out_dir.join("src_overlay.json").is_file());
}

#[test]
fn social_exports_two_presets_with_captions_and_brand() {
    if !common::ffmpeg_ready() {
        return;
    }
    if overlay::default_font().is_none() && !common::drawtext_without_font_works() {
        eprintln!("skipping social: no system font and no fontconfig on this machine");
        return;
    }
    let td = common::temp_dir("social");
    let input = common::clip(td.path(), "src.mp4", 1.0, true);
    let captions = td.path().join("captions.srt");
    std::fs::write(
        &captions,
        "1\n00:00:00,000 --> 00:00:00,500\nFirst caption\n\n2\n00:00:00,500 --> 00:00:00,900\nSecond caption\n",
    )
    .unwrap();
    let logo = common::image(td.path(), "logo.png", "white");
    let brand = td.path().join("brand_kit.json");
    std::fs::write(
        &brand,
        serde_json::json!({
            "handle": "@e2e",
            "name": "E2E Studio",
            "logo": logo.display().to_string(),
        })
        .to_string(),
    )
    .unwrap();
    let out_dir = td.path().join("out");

    social::run(&social::Options {
        input,
        presets: vec!["square".into(), "portrait".into()],
        mode: "crop".into(),
        captions: Some(captions),
        title: "E2E Title".into(),
        brand_kit: Some(brand),
        out: Some(out_dir.clone()),
    })
    .expect("social");

    let square = out_dir.join("src_square_1080x1080.mp4");
    let portrait = out_dir.join("src_portrait_1080x1350.mp4");
    common::assert_output(&square);
    common::assert_output(&portrait);
    assert_eq!(common::dimensions(&square), (1080, 1080));
    assert_eq!(common::dimensions(&portrait), (1080, 1350));
    common::assert_duration(&square, 1.0, 0.4);
    assert_eq!(std::fs::read_to_string(out_dir.join("social_title.txt")).unwrap(), "E2E Title");
    assert_eq!(std::fs::read_to_string(out_dir.join("social_handle.txt")).unwrap(), "@e2e");
    let manifest = common::json(&out_dir.join("social_exports.json"));
    assert_eq!(manifest["outputs"].as_array().unwrap().len(), 2);
}

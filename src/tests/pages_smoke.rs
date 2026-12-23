//! Renders every page of the real app headlessly with egui_kittest.
//!
//! This is the smoke test that catches panics, broken ids and layout errors in any page without
//! a GPU or a window. It drives the same `App` the exe runs.

use eframe::egui;
use egui_kittest::{Harness, kittest::Queryable};
use local_llm_gui::app::App;
use local_llm_gui::config::Page;
use local_llm_gui::flows::FlowId;
use local_llm_gui::paths;

#[test]
fn every_page_renders_headless() {
    let dir = std::env::temp_dir().join(format!("llm-gui-pages-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let models = dir.join("models");
    std::fs::create_dir_all(&models).unwrap();

    // Isolated settings: the real config is never read or written. A two-clip timeline with
    // one typed crossfade and one text clip is seeded so the editor renders the overlap band
    // and the text lane.
    let repo = paths::find_repo(None);
    let cfg = dir.join("config.json");
    let mut seed = serde_json::json!({
        "page": "Home",
        "tour_done": true,
        "editor_timeline": [
            { "name": "a.mp4", "seconds": 4.0, "speed": 1.0, "muted": false, "solo": false, "path": null },
            { "name": "b.mp4", "seconds": 6.0, "speed": 1.0, "muted": false, "solo": false, "path": null }
        ],
        "editor_transitions": [{ "after": 0, "seconds": 0.5, "kind": "wipe-left" }],
        "editor_texts": [{ "text": "seeded", "start": 0.5, "end": 3.0, "anim": "slide-left" }]
    });
    if let Some(root) = &repo {
        seed["repo"] = root.display().to_string().replace('\\', "/").into();
    }
    std::fs::write(&cfg, seed.to_string()).unwrap();

    // Safety: this test binary contains only this test, so nothing else reads the environment.
    unsafe {
        std::env::set_var("LOCAL_LLM_GUI_CONFIG", &cfg);
        std::env::set_var("MOCK_MODE", "true");
        std::env::set_var("MODELS_DIR", &models);
    }

    // The accessibility check stays on: every page must expose named widgets.
    let mut harness = Harness::builder().build_eframe(|cc| App::new(cc));
    harness.set_size(egui::vec2(1200.0, 800.0));

    let mut pages = vec![
        Page::Home,
        Page::Studio,
        Page::EditorSuite,
        Page::Queue,
        Page::Models,
        Page::Settings,
        Page::Preferences,
        Page::Docs,
        Page::Tour,
        Page::Coding,
    ];
    pages.extend(FlowId::ALL.iter().map(|id| Page::Flow(*id)));

    for page in pages {
        harness.state_mut().select(page);
        // A few passes without waiting for settle: the pages animate forever on purpose
        // (spinners, pulsing dots), so `run()` would never return. More frames also catch
        // widgets that only appear after the first layout.
        harness.run_steps(6);
    }

    // The crossfade and text clip seeded in the settings survive the editor render.
    let transitions = harness.state().transitions();
    assert_eq!(transitions.len(), 1, "the seeded crossfade is still on the timeline");
    assert!((transitions[0].seconds - 0.5).abs() < 1e-4, "{transitions:?}");
    assert_eq!(transitions[0].kind, "wipe-left", "the transition type survives too");
    let texts = harness.state().texts();
    assert_eq!(texts.len(), 1, "the seeded text clip is still on the lane");
    assert_eq!(texts[0].text, "seeded");
    assert_eq!(texts[0].anim, local_llm_media::text::TextAnim::SlideLeft);

    // Drive the editor with real input: M drops one marker per frame, never two.
    harness.state_mut().select(Page::EditorSuite);
    harness.run_steps(3);
    let markers = harness.state().marker_count();
    harness.key_press(egui::Key::M);
    harness.run_steps(2);
    assert_eq!(harness.state().marker_count(), markers + 1, "M drops a marker at the playhead");
    harness.key_press(egui::Key::M);
    harness.run_steps(2);
    assert_eq!(harness.state().marker_count(), markers + 1, "a second marker on the same frame is refused");

    // The editor meters decode a real clip: add a short tone and render the editor again.
    let tone = dir.join("tone.wav");
    if std::process::Command::new("ffmpeg")
        .args(["-v", "error", "-y", "-f", "lavfi", "-i", "sine=frequency=440:duration=1"])
        .arg(&tone)
        .status()
        .is_ok_and(|s| s.success())
    {
        harness.state_mut().add_asset_clip(tone);
        harness.state_mut().select(Page::EditorSuite);
        harness.run_steps(3);
        let levels = harness.state().editor_levels();
        assert_eq!(levels.len(), 18, "one level per bar");
        assert!(levels.iter().any(|v| *v > 0.5), "a tone is loud: {levels:?}");

        // Arrow keys nudge the selected clip by exactly one frame.
        let seconds = harness.state().selected_clip_seconds().expect("the tone clip is selected");
        harness.key_press(egui::Key::ArrowRight);
        harness.run_steps(2);
        let longer = harness.state().selected_clip_seconds().unwrap();
        assert!((longer - local_llm_gui::app::nudge_frames(seconds, 1, 30.0)).abs() < 1e-4, "ArrowRight lengthens one frame: {seconds} -> {longer}");
        harness.key_press(egui::Key::ArrowLeft);
        harness.run_steps(2);
        let back = harness.state().selected_clip_seconds().unwrap();
        assert!((back - seconds).abs() < 1e-4, "ArrowLeft shortens it back: {longer} -> {back}");
    }

    // The Razor toggle in the timeline toolbar flips the tool. Pointer clicks don't register
    // in the eframe harness, so drive it through the accessibility click action instead.
    assert!(!harness.state().razor_enabled());
    harness.get_by_label("Razor").click_accesskit();
    harness.run_steps(2);
    assert!(harness.state().razor_enabled(), "clicking Razor turns the tool on");

    // Interactive tutorials: starting one draws the coach-mark overlay, Enter moves on and
    // skipping marks it done.
    harness.state_mut().select(Page::Tour);
    harness.run_steps(3);
    harness.state_mut().start_tutorial(0);
    harness.run_steps(6);
    assert_eq!(harness.state().tutorial_running(), Some(("basics", 0)), "the basics tutorial runs");
    harness.key_press(egui::Key::Enter);
    harness.run_steps(4);
    assert_eq!(harness.state().tutorial_running(), Some(("basics", 1)), "Enter goes to the next step");
    harness.state_mut().skip_tutorial();
    harness.run_steps(2);
    assert!(harness.state().tutorial_running().is_none(), "skip closes the overlay");
    assert!(harness.state().tutorial_done("basics"), "skip is remembered");

    // A project file (the JSON the editor MCP edits) opens through the public API: clips and
    // crossfades land on the timeline, texts and exports are counted in the project summary.
    let project = dir.join("editor-project.json");
    std::fs::write(&project, serde_json::json!({
        "version": 1,
        "clips": [
            { "path": "a.mp4", "name": "a.mp4", "seconds": 4.0 },
            { "path": "b.mp4", "name": "b.mp4", "seconds": 6.0 }
        ],
        "transitions": [{ "after": 0, "seconds": 0.5 }],
        "texts": [{ "text": "hello", "start": 0.0, "end": 2.0 }],
        "exports": [{ "out": "out.mp4", "preset": "cut" }]
    }).to_string()).unwrap();
    harness.state_mut().load_editor_project(&project).unwrap();
    assert_eq!(harness.state().clip_count(), 2);
    assert_eq!(harness.state().transitions().len(), 1);
    assert_eq!(harness.state().transitions()[0].kind, "fade", "a project transition without a kind is a fade");
    assert_eq!(harness.state().texts().len(), 1);
    assert_eq!(harness.state().texts()[0].text, "hello");
    assert_eq!(harness.state().project_counts(), Some((1, 1)));

    // A broken file (and a missing one) is an error and keeps the loaded timeline.
    std::fs::write(&project, "{nope").unwrap();
    assert!(harness.state_mut().load_editor_project(&project).is_err());
    assert!(harness.state_mut().load_editor_project(&dir.join("missing.json")).is_err());
    assert_eq!(harness.state().clip_count(), 2);
    assert_eq!(harness.state().transitions().len(), 1);
    assert_eq!(harness.state().project_counts(), Some((1, 1)));

    unsafe {
        std::env::remove_var("LOCAL_LLM_GUI_CONFIG");
        std::env::remove_var("MOCK_MODE");
        std::env::remove_var("MODELS_DIR");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

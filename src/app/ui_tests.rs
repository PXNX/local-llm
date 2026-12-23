use crate::config::{Config, Page, Preferences, Workspace, WorkspaceSettings};
use crate::flows::FlowId;

#[test]
fn mock_mode_env_parses() {
    unsafe { std::env::set_var("MOCK_MODE", "true"); }
    assert!(crate::sys::mock_mode());
    unsafe { std::env::set_var("MOCK_MODE", "0"); }
    assert!(!crate::sys::mock_mode());
    unsafe { std::env::remove_var("MOCK_MODE"); }
}

#[test]
fn config_defaults_have_editor_suite_and_preferences() {
    let cfg = Config::default();
    assert!(matches!(cfg.page, Page::Home));
    assert!(cfg.workspaces.is_empty());
    assert!(cfg.preferences.autosave_projects);
}

#[test]
fn workspace_roundtrip_in_config_json() {
    let mut cfg = Config { active_workspace: "Demo".into(), ..Default::default() };
    cfg.workspaces.push(Workspace { name: "Demo".into(), path: "C:/tmp/demo".into() });
    cfg.preferences = Preferences { default_export_dir: "out".into(), default_import_dir: "in".into(), autosave_projects: true, show_advanced_flows: true, hw_accel: true, preview_proxy: false, auto_open_output: true };
    let json = cfg.to_json();
    let back: Config = serde_json::from_str(&json).unwrap();
    assert_eq!(back.active_workspace, "Demo");
    assert_eq!(back.workspaces[0].name, "Demo");
    assert_eq!(back.preferences.default_export_dir, "out");
    assert!(matches!(FlowId::Editor.category(), crate::flows::Category::Edit));
}

#[test]
fn workspace_settings_live_in_the_workspace_folder() {
    let dir = std::env::temp_dir().join(format!("local-llm-ws-ui-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("assets")).unwrap();
    std::fs::create_dir_all(dir.join("exports")).unwrap();
    let mut s = WorkspaceSettings::load(&dir);
    s.edit_mode = "auto".into();
    s.save(&dir).unwrap();
    let file = WorkspaceSettings::file(&dir);
    assert!(file.is_file());
    assert!(file.ends_with(".local-llm/workspace.json") || file.ends_with(".local-llm\\workspace.json"));
    assert_eq!(WorkspaceSettings::load(&dir).edit_mode, "auto");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn mock_server_serves_ollama_and_comfy_endpoints() {
    // Own ports and URLs: no shared environment, so this never races other tests.
    let ollama = local_llm_mock::MockServer::start(0).unwrap();
    let comfy = local_llm_mock::MockServer::start(0).unwrap();
    let get = |url: String| -> serde_json::Value {
        let mut resp = ureq::get(&url).call().unwrap();
        resp.body_mut().read_json().unwrap()
    };
    let tags = get(format!("{}/api/tags", ollama.url()));
    assert_eq!(tags["models"][0]["name"], "mock:latest");
    let stats = get(format!("{}/system_stats", comfy.url()));
    assert_eq!(stats["devices"][0]["name"], "Mock GPU");
    let mut resp = ureq::post(&format!("{}/prompt", comfy.url())).send_json(serde_json::json!({"prompt": {}})).unwrap();
    let prompt: serde_json::Value = resp.body_mut().read_json().unwrap();
    assert_eq!(prompt["prompt_id"], "mock-prompt");
}


#[test]
fn clamp_clip_seconds_limits_range() {
    assert_eq!(crate::app::clamp_clip_seconds(0.1), 0.5);
    assert_eq!(crate::app::clamp_clip_seconds(5.0), 5.0);
    assert_eq!(crate::app::clamp_clip_seconds(999.0), 120.0);
}


#[test]
fn trash_manifest_round_trips_and_drops_vanished_files() {
    use crate::app::{TrashItem, trash_load, trash_save};
    let dir = std::env::temp_dir().join(format!("local-llm-trash-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join(".trash_gui")).unwrap();
    let trashed = dir.join(".trash_gui").join("123_model.gguf");
    std::fs::write(&trashed, "x").unwrap();
    let item = TrashItem { original: dir.join("model.gguf"), trashed: trashed.clone(), label: "model".into(), at: 123 };
    trash_save(&dir, &[item]).unwrap();
    let back = trash_load(&dir);
    assert_eq!(back.len(), 1);
    assert_eq!(back[0].original, dir.join("model.gguf"));
    assert_eq!(back[0].at, 123);
    // a manifest entry whose file was removed by hand is not offered any more
    std::fs::remove_file(&trashed).unwrap();
    assert!(trash_load(&dir).is_empty());
    // a broken manifest is just empty
    std::fs::write(dir.join(".trash_gui").join("manifest.json"), "{nope").unwrap();
    assert!(trash_load(&dir).is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_editor_timeline_round_trips_in_config() {
    use crate::app::{EditorClip, TextClip};
    let mut cfg = Config::default();
    cfg.editor_timeline.push(EditorClip { name: "a.mp4".into(), seconds: 4.0, speed: 1.5, muted: true, solo: false, path: Some(std::path::PathBuf::from("C:/ws/a.mp4")) });
    cfg.editor_timeline.push(EditorClip { name: "Clip 2".into(), seconds: 5.0, speed: 1.0, muted: false, solo: false, path: None });
    cfg.editor_transitions.push(crate::app::Transition { after: 0, seconds: 0.5, kind: "wipe-left".into() });
    cfg.editor_texts.push(TextClip { text: "hello".into(), start: 0.5, end: 2.5, anim: local_llm_media::text::TextAnim::SlideLeft, ..Default::default() });
    let back: Config = serde_json::from_str(&cfg.to_json()).unwrap();
    assert_eq!(back.editor_timeline, cfg.editor_timeline);
    assert_eq!(back.editor_transitions, cfg.editor_transitions);
    assert_eq!(back.editor_texts, cfg.editor_texts);
    assert_eq!(back.editor_transitions[0].kind, "wipe-left");
    assert_eq!(back.editor_texts[0].anim, local_llm_media::text::TextAnim::SlideLeft);
}

#[test]
fn transition_kinds_round_trip_and_unknown_names_fall_back_to_fade() {
    use crate::app::Transition;
    let t = Transition { after: 0, seconds: 0.5, kind: "wipe-left".into() };
    assert_eq!(t.kind_name(), "wipe-left");
    assert_eq!(t.xfade(), local_llm_media::xfade::Transition::WipeLeft);
    // The ffmpeg spelling resolves too, matching `from_name`.
    assert_eq!(Transition { kind: "circleopen".into(), ..Default::default() }.xfade(), local_llm_media::xfade::Transition::CircleOpen);
    // Unknown names never break the timeline: they are a plain fade.
    assert_eq!(Transition { kind: "nonsense".into(), ..Default::default() }.xfade(), local_llm_media::xfade::Transition::Fade);
    assert_eq!(Transition { kind: "  ".into(), ..Default::default() }.kind_name(), "fade");
    // Timelines saved before the catalog existed have no kind field.
    let old: Transition = serde_json::from_str(r#"{"after":1,"seconds":0.4}"#).unwrap();
    assert_eq!(old.kind, "fade");
    assert_eq!(old.kind_name(), "fade");
}

#[test]
fn text_clips_load_with_defaults() {
    use crate::app::TextClip;
    let t: TextClip = serde_json::from_str(r#"{"text":"hey"}"#).unwrap();
    assert_eq!((t.start, t.end, t.font_size, t.color.as_str()), (0.0, 3.0, 48, "white"));
    assert_eq!(t.anim, local_llm_media::text::TextAnim::Fade);
    let custom: TextClip = serde_json::from_str(r##"{"text":"x","anim":"slide-left","color":"#ffcc00"}"##).unwrap();
    assert_eq!(custom.anim, local_llm_media::text::TextAnim::SlideLeft);
}

#[test]
fn the_transition_picker_toggles_per_band() {
    use crate::app::toggle_transition_menu;
    let pos = eframe::egui::pos2(10.0, 20.0);
    let open = toggle_transition_menu(None, 1, pos);
    assert_eq!(open, Some((1, pos)));
    assert_eq!(toggle_transition_menu(open, 1, pos), None, "the same band closes it");
    let other = eframe::egui::pos2(1.0, 2.0);
    assert_eq!(toggle_transition_menu(open, 0, other), Some((0, other)), "another band moves it");
}

#[test]
fn text_animation_helpers_follow_the_drawtext_math() {
    use crate::app::{text_alpha, text_offset};
    use local_llm_media::text::TextAnim;
    // Fade: in over the first 15% of the window, out over the last 15%.
    assert_eq!(text_alpha(TextAnim::Fade, 0.0), 0.0);
    assert!((text_alpha(TextAnim::Fade, 0.075) - 0.5).abs() < 1e-5);
    assert_eq!(text_alpha(TextAnim::Fade, 0.5), 1.0);
    assert!((text_alpha(TextAnim::Fade, 0.95) - 1.0 / 3.0).abs() < 1e-5);
    assert_eq!(text_alpha(TextAnim::Fade, 1.0), 0.0);
    // Outside its window nothing is drawn.
    assert_eq!(text_alpha(TextAnim::Fade, -0.1), 0.0);
    assert_eq!(text_alpha(TextAnim::Fade, 1.1), 0.0);
    // The typewriter stays opaque while it reveals.
    assert_eq!(text_alpha(TextAnim::Typewriter, 0.5), 1.0);
    assert_eq!(text_alpha(TextAnim::Typewriter, 0.0), 1.0);
    // A slide starts `distance` to the right and eases to x over the first 20%.
    assert_eq!(text_offset(TextAnim::SlideLeft, 0.0, 50.0), 50.0);
    assert_eq!(text_offset(TextAnim::SlideLeft, 0.1, 50.0), 25.0);
    assert_eq!(text_offset(TextAnim::SlideLeft, 0.5, 50.0), 0.0);
    // Only a slide moves.
    assert_eq!(text_offset(TextAnim::Fade, 0.0, 50.0), 0.0);
    assert_eq!(text_offset(TextAnim::Typewriter, 0.0, 50.0), 0.0);
}

#[test]
fn the_timeline_maps_to_the_editor_project_and_back() {
    use crate::app::{EditorClip, TextClip, Transition, project_from_timeline, texts_from_project, timeline_from_project};
    use std::path::PathBuf;
    let clips = vec![
        EditorClip { name: "a.mp4".into(), seconds: 4.0, speed: 1.5, muted: true, solo: true, path: Some(PathBuf::from("C:/ws/a.mp4")) },
        EditorClip { name: "Clip 2".into(), seconds: 5.0, speed: 1.0, muted: false, solo: false, path: None },
    ];
    let transitions = vec![Transition { after: 0, seconds: 0.5, kind: "circle-open".into() }];
    let texts = vec![TextClip { text: "hi".into(), start: 1.0, end: 2.0, anim: local_llm_media::text::TextAnim::Typewriter, ..Default::default() }];
    let project = project_from_timeline(&clips, &transitions, &texts);
    assert_eq!(project.version, local_llm_media::editor::VERSION);
    assert_eq!(project.clips.len(), 2);
    assert_eq!(project.clips[0].path, PathBuf::from("C:/ws/a.mp4"));
    assert_eq!(project.clips[0].speed, 1.5);
    assert!(project.clips[0].muted);
    assert!(project.clips[1].path.as_os_str().is_empty(), "a placeholder has no path");
    assert_eq!(project.transitions, [local_llm_media::editor::Transition { after: 0, seconds: 0.5, kind: "circle-open".into() }]);
    assert_eq!(project.texts[0].anim, local_llm_media::text::TextAnim::Typewriter);

    let (back, back_transitions) = timeline_from_project(&project);
    assert_eq!(back[0], EditorClip { solo: false, ..clips[0].clone() }, "solo is not in the project format");
    assert_eq!(back[1].path, None);
    assert_eq!(back_transitions, transitions);
    assert_eq!(texts_from_project(&project), texts);

    // A project written outside the GUI (the MCP service) loads with defaults filled in.
    let partial: local_llm_media::editor::EditorProject =
        serde_json::from_str(r#"{"clips":[{"path":"x.mp4"}],"transitions":[{"after":0,"seconds":0.5}]}"#).unwrap();
    let (clips, transitions) = timeline_from_project(&partial);
    assert_eq!(clips[0].name, "x.mp4");
    assert_eq!(clips[0].seconds, 5.0);
    assert_eq!(transitions[0].kind, "fade", "an old project without a kind loads as a fade");
    assert!(texts_from_project(&partial).is_empty());
}

#[test]
fn project_texts_land_on_the_text_lane() {
    use crate::app::{Transition, texts_from_project, timeline_from_project};
    use local_llm_media::editor::{Clip, EditorProject, Export, Text};
    let mut project = EditorProject::default();
    project.add_clip(Clip { path: "a.mp4".into(), name: "a".into(), seconds: 2.0, ..Default::default() }).unwrap();
    project.add_clip(Clip { path: "b.mp4".into(), name: "b".into(), seconds: 4.0, ..Default::default() }).unwrap();
    project.set_transition(0, 0.5).unwrap();
    project.add_text(Text { text: "hello".into(), start: 0.0, end: 2.0, ..Default::default() }).unwrap();
    project.record_export(Export { out: "out.mp4".into(), preset: "cut".into() });

    let (clips, transitions) = timeline_from_project(&project);
    assert_eq!(clips.len(), 2);
    assert_eq!(clips[0].path.as_deref(), Some(std::path::Path::new("a.mp4")));
    assert_eq!(transitions, [Transition { after: 0, seconds: 0.5, ..Default::default() }]);
    let texts = texts_from_project(&project);
    assert_eq!(texts.len(), 1);
    assert_eq!(texts[0].text, "hello");
    assert_eq!(texts[0].anim, local_llm_media::text::TextAnim::Fade);
    // The export log stays in the project: the timeline view drops it.
    assert_eq!(project.summary().exports, 1);
}

#[test]
fn xfade_chain_links_the_clips_in_order() {
    use crate::app::xfade_chain;
    assert_eq!(xfade_chain(&[4.0], 1.0), None);
    assert_eq!(
        xfade_chain(&[4.0, 6.0], 1.0).unwrap(),
        "[v0][v1]xfade=transition=fade:duration=1:offset=3[v]"
    );
    assert_eq!(
        xfade_chain(&[4.0, 6.0, 2.0], 1.0).unwrap(),
        "[v0][v1]xfade=transition=fade:duration=1:offset=3[vx1];[vx1][v2]xfade=transition=fade:duration=1:offset=8[v]"
    );
}

#[test]
fn the_crossfade_handle_springs_and_stays_in_range() {
    use crate::app::crossfade_handle_step;
    let (p, _) = crossfade_handle_step(0.0, 0.0, 0.5, 1.0, 0.016);
    assert!(p > 0.0 && p < 0.5, "moves toward the target, got {p}");
    // it converges
    let (mut p, mut v) = (0.0, 0.0);
    for _ in 0..240 {
        (p, v) = crossfade_handle_step(p, v, 0.5, 1.0, 0.016);
    }
    assert!((p - 0.5).abs() < 0.02, "settled at {p}");
    // the target is clamped to the maximum, and never below zero
    let (p, _) = crossfade_handle_step(0.4, 0.0, 99.0, 0.6, 0.016);
    assert!(p <= 0.6 && p > 0.4, "{p}");
    let (p, _) = crossfade_handle_step(0.1, 0.0, -5.0, 0.6, 0.016);
    assert!(p >= 0.0, "{p}");
    // long clips allow more than one second: the handle uses the whole range
    let (mut p, mut v) = (0.0, 0.0);
    for _ in 0..240 {
        (p, v) = crossfade_handle_step(p, v, 2.0, 2.5, 0.016);
    }
    assert!((p - 2.0).abs() < 0.02, "settled at {p}");
}

#[test]
fn the_animated_crossfade_demo_is_frame_driven_and_reproducible() {
    use crate::app::{DEMO_FRAME_DT, crossfade_demo_pos, crossfade_handle_step};

    let (start, target, max) = (0.5, 2.4, 2.5);
    // Frame 0 is the seeded start, before any step.
    assert_eq!(crossfade_demo_pos(0, start, target, max), (start, 0.0));
    // One frame is exactly one spring step with the fixed frame time: no wall clock involved.
    assert_eq!(crossfade_demo_pos(1, start, target, max), crossfade_handle_step(start, 0.0, target, max, DEMO_FRAME_DT));
    // Same frame number, same handle position.
    assert_eq!(crossfade_demo_pos(12, start, target, max), crossfade_demo_pos(12, start, target, max));
    // The handle only moves forward and never leaves the allowed range.
    let mut prev = start;
    for frame in 1..=30 {
        let (p, _) = crossfade_demo_pos(frame, start, target, max);
        assert!(p >= prev - 1e-4, "frame {frame} went backwards: {p} < {prev}");
        assert!((0.0..=max).contains(&p), "frame {frame} left the range: {p}");
        prev = p;
    }
    assert!(prev > start + 1.0, "30 frames should visibly move the handle, got {prev}");
}

#[test]
fn a_fade_is_limited_by_both_neighbours_and_pruned() {
    use crate::app::{EditorClip, Transition, crossfade_max, prune_transitions};
    let clip = |s: f32| EditorClip { name: "c".into(), seconds: s, speed: 1.0, muted: false, solo: false, path: None };
    let clips = [clip(4.0), clip(1.0), clip(6.0)];
    assert_eq!(crossfade_max(&clips, 0), 0.5, "half of the short middle clip");
    assert_eq!(crossfade_max(&clips, 1), 0.5);
    assert_eq!(crossfade_max(&clips, 2), 0.0, "nothing after the last clip");
    assert_eq!(crossfade_max(&[], 0), 0.0);
    // Out of range and doubled transitions are dropped, the first one per boundary wins.
    let mut ts = vec![
        Transition { after: 0, seconds: 0.3, kind: "zoom".into() },
        Transition { after: 5, seconds: 0.4, ..Default::default() },
        Transition { after: 0, seconds: 0.2, kind: "wipe-left".into() },
        Transition { after: 1, seconds: 0.0, ..Default::default() },
    ];
    prune_transitions(&mut ts, 3);
    assert_eq!(ts, [Transition { after: 0, seconds: 0.3, kind: "zoom".into() }], "the first one per boundary wins");
}

#[test]
fn a_crossfade_drag_maps_pixels_to_seconds() {
    use crate::app::crossfade_drag_seconds;
    // 10 s timeline on a 1000 px canvas: 100 px is one second.
    let d = crossfade_drag_seconds(0.5, 100.0, 1000.0, 10.0, 3.0, 30.0, false);
    assert!((d - 1.5).abs() < 1e-4, "{d}");
    // Clamped to the neighbours' limit and never negative.
    assert_eq!(crossfade_drag_seconds(0.5, 1000.0, 1000.0, 10.0, 3.0, 30.0, false), 3.0);
    assert_eq!(crossfade_drag_seconds(0.5, -1000.0, 1000.0, 10.0, 3.0, 30.0, false), 0.0);
    // Snapping lands on the frame grid.
    let snapped = crossfade_drag_seconds(0.5, 104.0, 1000.0, 10.0, 3.0, 30.0, true);
    assert!((snapped * 30.0 - (snapped * 30.0).round()).abs() < 1e-3, "{snapped}");
    // A zero-width canvas keeps the value it had.
    assert_eq!(crossfade_drag_seconds(0.5, 100.0, 0.0, 10.0, 3.0, 30.0, false), 0.5);
}

#[test]
fn the_crossfade_handle_is_hit_by_its_x() {
    use crate::app::crossfade_handle_at;
    let centres = [120.0, 360.0];
    assert_eq!(crossfade_handle_at(&centres, 124.0, 8.0), Some(0));
    assert_eq!(crossfade_handle_at(&centres, 355.0, 8.0), Some(1), "nearest wins");
    assert_eq!(crossfade_handle_at(&centres, 240.0, 8.0), None);
    assert_eq!(crossfade_handle_at(&[], 0.0, 8.0), None);
}

#[test]
fn xfade_offsets_follow_the_shortened_timeline() {
    use crate::app::{Transition, xfade_offsets};
    assert!(xfade_offsets(&[4.0], 1.0).is_empty(), "one clip has nothing to fade");
    assert!(xfade_offsets(&[4.0, 6.0], 0.0).is_empty(), "no fade, no chain");
    assert_eq!(xfade_offsets(&[4.0, 6.0, 2.0], 1.0), [3.0, 8.0]);
    // a fade longer than the material so far never gets a negative offset
    assert_eq!(xfade_offsets(&[1.0, 2.0], 5.0), [0.0]);
    // the end matches the span model with the same fades
    let clip = |s: f32| crate::app::EditorClip { name: "c".into(), seconds: s, speed: 1.0, muted: false, solo: false, path: None };
    let (_, total) = crate::app::timeline_spans(&[clip(4.0), clip(6.0), clip(2.0)], &[Transition { after: 0, seconds: 1.0, ..Default::default() }, Transition { after: 1, seconds: 1.0, ..Default::default() }]);
    let last = *xfade_offsets(&[4.0, 6.0, 2.0], 1.0).last().unwrap();
    assert!((last + 1.0 + 2.0 - 1.0 - total).abs() < 0.001, "last fade + tail = total");
}

#[test]
fn crossfades_overlap_clips_and_shorten_the_timeline() {
    use crate::app::{EditorClip, Transition, timeline_spans};
    let clip = |s: f32| EditorClip { name: "c".into(), seconds: s, speed: 1.0, muted: false, solo: false, path: None };
    let clips = vec![clip(4.0), clip(6.0), clip(2.0)];
    let (spans, total) = timeline_spans(&clips, &[]);
    assert_eq!(spans, vec![(0.0, 4.0), (4.0, 6.0), (10.0, 2.0)]);
    assert_eq!(total, 12.0);
    let (spans, total) = timeline_spans(&clips, &[Transition { after: 0, seconds: 1.0, ..Default::default() }]);
    assert_eq!(spans[1].0, 3.0);
    assert_eq!(total, 11.0);
    // a fade longer than half of either clip is clamped, and one after the last clip does nothing
    let (spans, _) = timeline_spans(&clips, &[Transition { after: 0, seconds: 99.0, ..Default::default() }]);
    assert_eq!(spans[1].0, 2.0);
    let (spans, total) = timeline_spans(&clips, &[Transition { after: 2, seconds: 1.0, ..Default::default() }]);
    assert_eq!(spans, vec![(0.0, 4.0), (4.0, 6.0), (10.0, 2.0)]);
    assert_eq!(total, 12.0);
}

#[test]
fn the_tour_has_steps_and_stays_in_range() {
    use crate::app::tour::{STEPS, Step};
    assert!(!STEPS.is_empty());
    for s in STEPS {
        assert!(!s.title.is_empty() && !s.body.is_empty() && !s.tip.is_empty());
    }
    assert_eq!(Step::next(0), 1);
    assert_eq!(Step::next(STEPS.len() - 1), STEPS.len() - 1, "stops at the end");
    assert_eq!(Step::back(0), 0);
    assert_eq!(Step::back(2), 1);
    assert!((Step::progress(0) - 1.0 / STEPS.len() as f32).abs() < 1e-6);
    assert_eq!(Step::progress(STEPS.len() - 1), 1.0);
}

#[test]
fn the_proxy_size_follows_the_preference() {
    use crate::app::proxy_max_width;
    assert_eq!(proxy_max_width(false), 0, "full resolution by default");
    assert_eq!(proxy_max_width(true), 480);
}

#[test]
fn the_frame_time_stays_inside_the_clip() {
    use crate::app::frame_time;
    // second clip of a 10 s timeline: starts at 4 s, lasts 6 s
    assert_eq!(frame_time(0.0, 10.0, 4.0, 6.0), 0.0, "before the clip is its first frame");
    assert_eq!(frame_time(0.5, 10.0, 4.0, 6.0), 1.0);
    assert_eq!(frame_time(1.0, 10.0, 4.0, 6.0), 6.0, "never past the clip");
    assert_eq!(frame_time(0.9, 10.0, 4.0, 6.0), 5.0);
    assert_eq!(frame_time(0.5, 0.0, 4.0, 6.0), 0.0);
    assert_eq!(frame_time(0.5, 10.0, 4.0, 0.0), 0.0);
}

#[test]
fn the_playhead_moves_in_real_time() {
    use crate::app::advance_playhead;
    // 10 s timeline at 1x: half a second of wall time is 5% of the sequence
    assert!((advance_playhead(0.0, 0.5, 1.0, 10.0) - 0.05).abs() < 1e-6);
    // 2x is twice as fast, a longer timeline moves slower
    assert!((advance_playhead(0.0, 0.5, 2.0, 10.0) - 0.10).abs() < 1e-6);
    assert!((advance_playhead(0.0, 0.5, 1.0, 20.0) - 0.025).abs() < 1e-6);
    // never past the end, never backwards for an empty timeline, rate is clamped
    assert_eq!(advance_playhead(0.99, 5.0, 1.0, 1.0), 1.0);
    assert_eq!(advance_playhead(0.3, 0.5, 1.0, 0.0), 0.3);
    assert_eq!(advance_playhead(0.0, 1.0, 100.0, 1.0), 1.0);
}

#[test]
fn the_ai_plan_follows_the_timeline() {
    use crate::app::{EditorClip, plan_from_timeline};
    let clip = |name: &str, path: bool, muted: bool| EditorClip {
        name: name.into(),
        seconds: 5.0,
        speed: 1.0,
        muted,
        solo: false,
        path: path.then(|| std::path::PathBuf::from("C:/ws/a.mp4")),
    };
    let empty = plan_from_timeline(&[], 0.0);
    assert_eq!(empty, ["Export master + social"]);
    let one = plan_from_timeline(&[clip("a.mp4", true, false)], 5.0);
    assert_eq!(one, ["Trim a.mp4", "Export master + social"]);
    let many = plan_from_timeline(&[clip("a.mp4", true, true), clip("Clip 2", false, false)], 120.0);
    assert_eq!(many, ["Trim a.mp4", "Replace placeholder Clip 2", "Balance audio (mute/solo)", "Crossfade the joins", "Captions + chapters", "Export master + social"]);
}

#[test]
fn output_opens_only_after_success_and_when_asked() {
    use crate::app::output_to_open;
    use crate::jobs::State;
    let dir = std::path::Path::new("C:/ws/exports");
    assert_eq!(output_to_open(true, &State::Finished(0), dir), Some(dir.to_path_buf()));
    assert_eq!(output_to_open(false, &State::Finished(0), dir), None);
    assert_eq!(output_to_open(true, &State::Finished(1), dir), None);
    assert_eq!(output_to_open(true, &State::Failed("boom".into()), dir), None);
    assert_eq!(output_to_open(true, &State::Cancelled, dir), None);
}

#[test]
fn timeline_export_args_keep_clip_order() {
    use crate::app::timeline_export_args;
    let clips = vec![std::path::PathBuf::from("a.mp4"), std::path::PathBuf::from("b.mp4")];
    let out = std::path::Path::new("C:/ws/exports/timeline-1.mp4");
    assert_eq!(
        timeline_export_args(&clips, out, 0.0),
        ["--input", "a.mp4", "--input", "b.mp4", "--reencode", "--out", "C:/ws/exports/timeline-1.mp4"]
    );
    assert_eq!(
        timeline_export_args(&clips, out, 0.5),
        ["--input", "a.mp4", "--input", "b.mp4", "--reencode", "--crossfade", "0.5", "--out", "C:/ws/exports/timeline-1.mp4"]
    );
}


#[test]
fn snap_playhead_snaps_near_mark() {
    use crate::app::snap_playhead;
    let marks = [0.0, 0.25, 0.5, 1.0];
    assert_eq!(snap_playhead(0.24, &marks, 0.02), 0.25);
    assert_eq!(snap_playhead(0.20, &marks, 0.02), 0.20);
}


#[test]
fn spring_step_moves_toward_target() {
    use crate::app::spring_step;
    let (p, v) = spring_step(0.0, 0.0, 1.0, 1.0/60.0);
    assert!(p > 0.0);
    assert!(v > 0.0);
    let (p2, _) = spring_step(0.99, 0.0, 1.0, 1.0/60.0);
    assert!(p2 >= 0.99);
}


#[test]
fn reorder_clip_bounds() {
    use crate::app::reorder_clip;
    assert_eq!(reorder_clip(3, 0, 2), Some((0,2)));
    assert_eq!(reorder_clip(3, 1, 1), None);
    assert_eq!(reorder_clip(3, 5, 1), None);
}


#[test]
fn trim_seconds_clamps() {
    use crate::app::trim_seconds;
    assert_eq!(trim_seconds(5.0, 1.0), 6.0);
    assert_eq!(trim_seconds(0.5, -2.0), 0.5);
    assert_eq!(trim_seconds(119.0, 10.0), 120.0);
}


#[test]
fn editor_studio_layout_renders_headless() {
    use eframe::egui;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    let play_clicked = std::rc::Rc::new(std::cell::Cell::new(false));
    let play_clicked2 = play_clicked.clone();
    let mut harness = Harness::new_ui(move |ui| {
        ui.heading("LOCAL LLM VIDEO STUDIO");
        ui.horizontal(|ui| {
            ui.label("Mode: Assisted AI + manual");
            if ui.button("Play").clicked() { play_clicked2.set(true); }
            let _ = ui.button("Queue export");
        });
        ui.separator();
        ui.horizontal(|ui| {
            ui.group(|ui| { ui.set_min_size(egui::vec2(180.0, 120.0)); ui.label("Media bin"); let _ = ui.button("Import media"); });
            ui.group(|ui| { ui.set_min_size(egui::vec2(320.0, 120.0)); ui.label("Program monitor"); ui.label("00:00.0 / 00:15.0"); });
            ui.group(|ui| { ui.set_min_size(egui::vec2(200.0, 120.0)); ui.label("Inspector"); let mut snap = true; ui.checkbox(&mut snap, "Magnetic snap"); });
        });
        ui.separator();
        ui.label("Timeline");
        let (rect, _) = ui.allocate_exact_size(egui::vec2(720.0, 60.0), egui::Sense::hover());
        let p = ui.painter_at(rect);
        p.rect_filled(rect, 8.0, egui::Color32::from_rgb(20,24,32));
        p.rect_filled(egui::Rect::from_min_size(rect.min + egui::vec2(10.0,10.0), egui::vec2(200.0,40.0)), 6.0, egui::Color32::from_rgb(60,100,180));
        p.rect_filled(egui::Rect::from_min_size(rect.min + egui::vec2(216.0,10.0), egui::vec2(160.0,40.0)), 6.0, egui::Color32::from_rgb(60,150,110));
        p.line_segment([egui::pos2(rect.left()+120.0, rect.top()), egui::pos2(rect.left()+120.0, rect.bottom())], egui::Stroke::new(2.0, egui::Color32::from_rgb(255,191,95)));
    });

    harness.get_by_label("Play").click();
    harness.run();
    assert!(play_clicked.get());
}


#[test]
fn split_clip_seconds_works() {
    use crate::app::split_clip_seconds;
    let (a,b) = split_clip_seconds(10.0, 0.5).unwrap();
    assert!((a-5.0).abs() < 0.01);
    assert!((b-5.0).abs() < 0.01);
    assert!(split_clip_seconds(0.8, 0.5).is_none());
}


#[test]
fn damp_inertia_decays_to_zero() {
    use crate::app::damp_inertia;
    let mut v = 2.0;
    for _ in 0..120 { v = damp_inertia(v, 1.0/60.0); }
    assert!(v.abs() < 0.001);
}


#[test]
fn normalize_loop_range_orders_and_clamps() {
    use crate::app::normalize_loop_range;
    assert_eq!(normalize_loop_range(0.8, 0.2), (0.2, 0.8));
    assert_eq!(normalize_loop_range(-1.0, 2.0), (0.0, 1.0));
    assert_eq!(normalize_loop_range(0.5, 0.505), (0.0, 1.0));
}


#[test]
fn nearest_marker_finds_next_and_prev() {
    use crate::app::nearest_marker;
    let m = vec![0.1, 0.4, 0.8];
    assert_eq!(nearest_marker(&m, 0.2, 1), Some(0.4));
    assert_eq!(nearest_marker(&m, 0.6, -1), Some(0.4));
    assert_eq!(nearest_marker(&m, 0.9, 1), None);
}


#[test]
fn clamp_clip_speed_limits() {
    use crate::app::clamp_clip_speed;
    assert_eq!(clamp_clip_speed(0.1), 0.25);
    assert_eq!(clamp_clip_speed(2.0), 2.0);
    assert_eq!(clamp_clip_speed(9.0), 4.0);
}


#[test]
fn clip_at_finds_the_clip_under_a_fraction() {
    use crate::app::{EditorClip, clip_at};
    let clip = |seconds: f32| EditorClip { name: "c".into(), seconds, speed: 1.0, muted: false, solo: false, path: None };
    let clips = [clip(4.0), clip(6.0)];
    let near = |got: Option<(usize, f32)>, want: (usize, f32)| {
        let (i, local) = got.expect("a clip under the position");
        assert_eq!(i, want.0);
        assert!((local - want.1).abs() < 1e-4, "{local} != {}", want.1);
    };
    near(clip_at(&clips, 0.0, 10.0), (0, 0.0));
    near(clip_at(&clips, 0.2, 10.0), (0, 0.5));
    near(clip_at(&clips, 0.4, 10.0), (1, 0.0)); // a boundary belongs to the next clip
    near(clip_at(&clips, 0.7, 10.0), (1, 0.5));
    near(clip_at(&clips, 1.0, 10.0), (1, 1.0));
    assert_eq!(clip_at(&clips, 0.5, 0.0), None);
    assert_eq!(clip_at(&[], 0.5, 10.0), None);
}


#[test]
fn razor_parts_keeps_the_requested_side() {
    use crate::app::{RazorKeep, razor_parts};
    assert_eq!(razor_parts(10.0, 0.5, RazorKeep::Both), Some((Some(5.0), Some(5.0))));
    assert_eq!(razor_parts(10.0, 0.5, RazorKeep::Left), Some((Some(5.0), None)));
    assert_eq!(razor_parts(10.0, 0.5, RazorKeep::Right), Some((None, Some(5.0))));
    // never cut on an edge, and never through a too-short clip
    assert_eq!(razor_parts(10.0, 0.01, RazorKeep::Both), None);
    assert_eq!(razor_parts(10.0, 0.99, RazorKeep::Both), None);
    assert_eq!(razor_parts(0.8, 0.5, RazorKeep::Both), None);
}


#[test]
fn frame_nudge_quantizes_to_the_grid() {
    use crate::app::{nudge_frames, nudge_playhead, quantize_to_frame};
    assert!((quantize_to_frame(1.01, 30.0) - 1.0).abs() < 1e-5);
    assert!((quantize_to_frame(0.01, 30.0) - 1.0 / 30.0).abs() < 1e-5, "never shorter than one frame");
    assert!((nudge_frames(1.0, 1, 30.0) - 31.0 / 30.0).abs() < 1e-5);
    assert!((nudge_frames(1.0, -5, 30.0) - 25.0 / 30.0).abs() < 1e-5);
    assert_eq!(nudge_frames(0.5, -1, 30.0), 0.5, "clamped to the clip range");
    // the playhead moves in whole frames of a 10 s timeline
    assert!((nudge_playhead(0.5, 1, 30.0, 10.0) - 151.0 / 300.0).abs() < 1e-5);
    assert_eq!(nudge_playhead(0.5, -1000, 30.0, 10.0), 0.0);
    assert_eq!(nudge_playhead(0.5, 1000, 30.0, 10.0), 1.0);
    assert_eq!(nudge_playhead(0.3, 1, 30.0, 0.0), 0.3);
}


#[test]
fn editor_fps_clamps_junk() {
    use crate::app::editor_fps;
    assert_eq!(editor_fps(30.0), 30.0);
    assert_eq!(editor_fps(0.0), 1.0);
    assert_eq!(editor_fps(1000.0), 240.0);
    assert_eq!(editor_fps(f32::NAN), 30.0);
}


#[test]
fn markers_dedupe_on_the_same_frame() {
    use crate::app::add_marker;
    let mut m = Vec::new();
    assert!(add_marker(&mut m, 0.5, 10.0, 30.0));
    assert!(!add_marker(&mut m, 0.5, 10.0, 30.0), "the same frame is not stacked");
    assert!(!add_marker(&mut m, 0.5005, 10.0, 30.0), "within half a frame");
    assert!(add_marker(&mut m, 0.2, 10.0, 30.0));
    assert_eq!(m, vec![0.2, 0.5], "kept sorted");
    assert!(add_marker(&mut m, 2.0, 10.0, 30.0));
    assert_eq!(m.last(), Some(&1.0), "clamped to the timeline");
    // without a timeline a millisecond is the smallest step
    let mut z = Vec::new();
    assert!(add_marker(&mut z, 0.5, 0.0, 30.0));
    assert!(!add_marker(&mut z, 0.5004, 0.0, 30.0));
}

//! Renders every page of the real app headlessly with egui_kittest.
//!
//! This is the smoke test that catches panics, broken ids and layout errors in any page without
//! a GPU or a window. It drives the same `App` the exe runs.

use eframe::egui;
use egui_kittest::Harness;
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

    // Isolated settings: the real config is never read or written.
    let repo = paths::find_repo(None);
    let cfg = dir.join("config.json");
    let json = match &repo {
        Some(root) => format!(r#"{{ "repo": {:?}, "page": "Home" }}"#, root.display().to_string().replace('\\', "/")),
        None => r#"{ "page": "Home" }"#.to_string(),
    };
    std::fs::write(&cfg, json).unwrap();

    // Safety: this test binary contains only this test, so nothing else reads the environment.
    unsafe {
        std::env::set_var("LOCAL_LLM_GUI_CONFIG", &cfg);
        std::env::set_var("MOCK_MODE", "true");
        std::env::set_var("MODELS_DIR", &models);
    }

    // The accessibility check is about widget names, not about the pages rendering; keep the
    // smoke test focused on panics/layout.
    let mut harness = Harness::builder().with_accessibility_check(false).build_eframe(|cc| App::new(cc));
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
        Page::Coding,
    ];
    pages.extend(FlowId::ALL.iter().map(|id| Page::Flow(*id)));

    for page in pages {
        harness.state_mut().select(page);
        // Two passes without waiting for settle: the pages animate forever on purpose
        // (spinners, pulsing dots), so `run()` would never return.
        harness.run_steps(2);
    }

    unsafe {
        std::env::remove_var("LOCAL_LLM_GUI_CONFIG");
        std::env::remove_var("MOCK_MODE");
        std::env::remove_var("MODELS_DIR");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

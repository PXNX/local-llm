//! Integration tests for the GUI library: everything that runs without opening a window.
//!
//! They use only the public surface of `local-llm-gui`, the way an external tool or a future
//! headless test harness would.

use local_llm_gui::{config, docs, flows, markdown, paths};

fn temp_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("llm-gui-it-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn general_config_round_trips_through_json() {
    let cfg = config::Config { dark: false, sounds: false, bench_speed_factor: 0.5, ..Default::default() };
    let back: config::Config = serde_json::from_str(&cfg.to_json()).unwrap();
    assert!(!back.dark);
    assert!(!back.sounds);
    assert_eq!(back.bench_speed_factor, 0.5);
    assert_eq!(back.models_tab, "");
}

#[test]
fn unknown_saved_pages_land_on_home() {
    let cfg: config::Config = serde_json::from_str(r#"{ "page": "NoSuchPage" }"#).unwrap();
    assert!(matches!(cfg.page, config::Page::Home));
    let cfg: config::Config = serde_json::from_str(r#"{ "page": "Docs" }"#).unwrap();
    assert!(matches!(cfg.page, config::Page::Docs));
}

#[test]
fn workspace_settings_are_written_into_the_workspace() {
    let dir = temp_dir("ws");
    std::fs::create_dir_all(dir.join("assets")).unwrap();
    let mut settings = config::WorkspaceSettings::load(&dir);
    assert_eq!(settings.name, dir.file_name().unwrap().to_string_lossy());
    settings.edit_mode = "assisted".into();
    settings.notes = "intro cut".into();
    let file = settings.save(&dir).unwrap();
    assert_eq!(file, config::WorkspaceSettings::file(&dir));
    assert!(file.starts_with(&dir), "settings live inside the workspace");
    let back = config::WorkspaceSettings::load(&dir);
    assert_eq!(back.edit_mode, "assisted");
    assert_eq!(back.notes, "intro cut");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn registering_a_workspace_is_idempotent_and_activates_it() {
    let dir = temp_dir("reg");
    let mut cfg = config::Config::default();
    cfg.register_workspace(&dir);
    cfg.register_workspace(&dir);
    assert_eq!(cfg.workspaces.len(), 1);
    assert_eq!(cfg.active_workspace, cfg.workspaces[0].name);
    assert!(config::WorkspaceSettings::file(&dir).is_file());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn every_embedded_doc_parses_and_keeps_its_text() {
    assert!(!docs::DOCS.is_empty());
    for doc in docs::DOCS {
        let blocks = markdown::parse(doc.body);
        assert!(!blocks.is_empty(), "{}", doc.path);
        let check = |line: &str| {
            // plain() drops exactly the inline markers - no character may disappear
            assert_eq!(markdown::plain(line), strip_inline(line), "{}: {line:?}", doc.path);
        };
        for block in &blocks {
            match block {
                markdown::Block::Heading { text, .. }
                | markdown::Block::Paragraph(text)
                | markdown::Block::Quote(text) => check(text),
                markdown::Block::Bullet { text, .. } | markdown::Block::Numbered { text, .. } => check(text),
                // code is verbatim: every line must come back exactly as it is in the source
                markdown::Block::Code { lines, .. } => {
                    for line in lines {
                        assert!(doc.body.contains(line.as_str()), "{}: code line changed: {line:?}", doc.path);
                    }
                }
                markdown::Block::Table { header, rows } => {
                    header.iter().chain(rows.iter().flatten()).for_each(|cell| check(cell));
                }
                markdown::Block::Rule | markdown::Block::Blank => {}
            }
        }
    }
}

/// The line with its inline markers removed the way `plain()` must: `[text](url)` becomes `text`.
fn strip_inline(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    let mut code = false;
    while let Some(c) = rest.chars().next() {
        let len = c.len_utf8();
        match c {
            '\\' if !code => match rest[len..].chars().next() {
                Some(next) => {
                    out.push(next);
                    rest = &rest[len + next.len_utf8()..];
                }
                None => {
                    out.push('\\');
                    rest = &rest[len..];
                }
            },
            '`' => {
                code = !code;
                rest = &rest[len..];
            }
            '*' if !code && rest[len..].starts_with('*') => rest = &rest[2..],
            '*' if !code => rest = &rest[1..],
            '[' if !code => {
                if let Some((text, consumed)) = link_text(rest) {
                    out.push_str(&strip_inline(text));
                    rest = &rest[consumed..];
                } else {
                    out.push('[');
                    rest = &rest[len..];
                }
            }
            _ => {
                out.push(c);
                rest = &rest[len..];
            }
        }
    }
    out
}

/// The label and byte length of a `[label](url)` at the start of `s`.
fn link_text(s: &str) -> Option<(&str, usize)> {
    let mut depth = 0;
    for (i, b) in s.bytes().enumerate() {
        match b {
            b'[' => depth += 1,
            b']' => {
                depth -= 1;
                if depth == 0 {
                    let url = s[i + 1..].strip_prefix('(')?;
                    let close = url.find(')')?;
                    return Some((&s[1..i], i + 2 + close + 1));
                }
            }
            _ => {}
        }
    }
    None
}

#[test]
fn tools_docs_are_linked_from_their_scripts() {
    // Every workflow script folder that has a guide must resolve to it.
    for doc in docs::DOCS.iter().filter(|d| d.category == "tools") {
        let name = doc.path.trim_start_matches("tools/").trim_end_matches(".md");
        if name == "README" || name == "cli" {
            continue;
        }
        let script = format!("workflows/{name}/main.py");
        assert_eq!(docs::for_script(&script).map(|d| d.path), Some(doc.path), "{script}");
    }
    assert!(docs::for_script("README.md").is_none());
}

#[test]
fn every_doc_has_a_unique_path_and_a_title() {
    let mut paths: Vec<&str> = docs::DOCS.iter().map(|d| d.path).collect();
    paths.sort();
    paths.dedup();
    assert_eq!(paths.len(), docs::DOCS.len());
    for doc in docs::DOCS {
        assert!(doc.path.ends_with(".md"));
        assert!(!doc.title.trim().is_empty(), "{}", doc.path);
        assert!(!doc.category.is_empty(), "{}", doc.path);
    }
}

#[test]
fn models_env_points_every_tool_at_one_folder() {
    let env: Vec<(&str, std::path::PathBuf)> = paths::models_env(std::path::Path::new("D:/ai"));
    for key in ["MODELS_DIR", "OLLAMA_MODELS", "HF_HOME", "TORCH_HOME", "U2NET_HOME"] {
        assert!(env.iter().any(|(k, v)| *k == key && v.starts_with("D:/ai")), "{key}");
    }
}

#[test]
fn every_flow_has_a_title_blurb_and_category() {
    let forms = flows::Forms::default();
    for id in flows::FlowId::ALL {
        let flow = forms.get(id);
        assert!(!flow.title().trim().is_empty(), "{}", forms.get(id).script());
        assert!(!flow.blurb().trim().is_empty(), "{}", forms.get(id).script());
        assert!(!flow.script().trim().is_empty(), "{}", forms.get(id).script());
        assert!(!id.category().label().is_empty());
        // every flow belongs to exactly one category list
        assert!(flows::Category::ALL.iter().any(|c| *c == id.category()), "{}", forms.get(id).script());
    }
}

#[test]
fn every_form_round_trips_through_presets() {
    let mut forms = flows::Forms::default();
    for id in flows::FlowId::ALL {
        let saved = forms.settings(id);
        assert!(saved.is_object(), "{}", forms.get(id).script());
        forms.set_settings(id, saved.clone()).unwrap();
        assert_eq!(forms.settings(id), saved);
    }
}

#[test]
fn rust_flows_name_a_real_cli_command() {
    let forms = flows::Forms::default();
    let commands = ["trim", "merge", "speed", "transform", "extract", "compare", "slideshow", "audio-mix", "adjust", "overlay", "social", "chapters", "gallery", "asset-scan", "media-qa"];
    for id in flows::FlowId::ALL {
        if let Some(tool) = forms.get(id).rust_tool() {
            assert!(commands.contains(&tool), "{} ({}) is not a local-llm-tools command", tool, forms.get(id).script());
        }
    }
}

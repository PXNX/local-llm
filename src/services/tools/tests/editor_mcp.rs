//! End-to-end test of `local-llm-tools editor-mcp`: one scripted stdio session from initialize
//! to an export, checking both the JSON-RPC replies and the project file left on disk.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{Value, json};

fn exe() -> String {
    env!("CARGO_BIN_EXE_local-llm-tools").to_string()
}

fn have_ffmpeg() -> bool {
    Command::new("ffmpeg").arg("-version").output().map(|o| o.status.success()).unwrap_or(false)
}

/// A 1 s 160x120 test clip with audio.
fn make_clip(dir: &Path, name: &str) -> PathBuf {
    let out = dir.join(name);
    let status = Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-y", "-f", "lavfi", "-i", "testsrc2=size=160x120:rate=15:duration=1", "-f", "lavfi", "-i", "sine=frequency=440:sample_rate=44100:duration=1", "-c:v", "libx264", "-preset", "ultrafast", "-pix_fmt", "yuv420p", "-c:a", "aac", "-shortest"])
        .arg(&out)
        .status()
        .expect("could not start ffmpeg");
    assert!(status.success(), "ffmpeg failed creating {}", out.display());
    out
}

/// Runs the server with every request line, closes stdin and returns the parsed reply lines.
fn session(project: &Path, lines: &[String]) -> Vec<Value> {
    let mut child = Command::new(exe())
        .args(["editor-mcp", "--project"])
        .arg(project)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("could not start editor-mcp");
    {
        let stdin = child.stdin.as_mut().unwrap();
        for line in lines {
            writeln!(stdin, "{line}").unwrap();
        }
    }
    drop(child.stdin.take());
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "server failed: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("bad reply line {l:?}: {e}")))
        .collect()
}

fn by_id(replies: &[Value], id: i64) -> &Value {
    replies.iter().find(|r| r["id"] == id).unwrap_or_else(|| panic!("no reply for id {id}: {replies:?}"))
}

/// The JSON payload of a successful tool call.
fn content(reply: &Value) -> Value {
    assert_eq!(reply["result"]["isError"], false, "{reply}");
    let text = reply["result"]["content"][0]["text"].as_str().unwrap();
    serde_json::from_str(text).unwrap()
}

fn call(id: i64, tool: &str, args: Value) -> String {
    json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {"name": tool, "arguments": args}}).to_string()
}

#[test]
fn a_scripted_session_edits_and_exports_the_project() {
    let td = tempfile::tempdir().unwrap();
    let real = have_ffmpeg();
    let (a, b) = if real {
        (make_clip(td.path(), "a.mp4"), make_clip(td.path(), "b.mp4"))
    } else {
        // The protocol part works without ffmpeg: any file can be a clip, only export needs media.
        let a = td.path().join("a.mp4");
        let b = td.path().join("b.mp4");
        fs::write(&a, "not really a video").unwrap();
        fs::write(&b, "not really a video").unwrap();
        (a, b)
    };
    let project = td.path().join("editor/project.json");
    let out = td.path().join("final.mp4");

    let mut lines = vec![
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2024-11-05", "capabilities": {}, "clientInfo": {"name": "test", "version": "0"}}}).to_string(),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}).to_string(),
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}).to_string(),
        call(3, "editor_add_clip", json!({"path": a})),
        call(4, "editor_add_clip", json!({"path": b, "seconds": 1.0})),
        call(5, "editor_set_transition", json!({"after": 0, "seconds": 0.25})),
        call(6, "editor_add_text", json!({"text": "hello", "start": 0.0, "end": 1.5})),
        // Invalid: there is no clip pair after index 9.
        call(7, "editor_set_transition", json!({"after": 9, "seconds": 0.5})),
    ];
    if real {
        lines.push(call(8, "editor_export", json!({"out": out})));
    }
    let replies = session(&project, &lines);

    // initialize: editor capabilities over stdio
    let init = by_id(&replies, 1);
    assert_eq!(init["result"]["serverInfo"]["name"], "local-llm-editor");
    assert_eq!(init["result"]["protocolVersion"], "2024-11-05");
    assert!(init["result"]["capabilities"]["tools"].is_object());

    // tools/list: exactly the four editor tools
    let tools = by_id(&replies, 2);
    let names: Vec<&str> = tools["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["editor_add_clip", "editor_set_transition", "editor_add_text", "editor_export"]);

    // edits: every call reports the new counts
    let first = content(by_id(&replies, 3));
    assert_eq!(first["clips"], 1);
    assert_eq!(first["name"], "a.mp4");
    let second = content(by_id(&replies, 4));
    assert_eq!(second["clips"], 2);
    assert!(second["seconds"].as_f64().unwrap() > 0.0);
    assert_eq!(content(by_id(&replies, 5))["transitions"], 1);
    assert_eq!(content(by_id(&replies, 6))["texts"], 1);

    // invalid call: a JSON-RPC error, not a crashed server
    assert_eq!(by_id(&replies, 7)["error"]["code"], -32602);
    // the notification got no reply: one reply per request
    assert_eq!(replies.len(), lines.len() - 1);

    // the project file holds the edits, with defaults filled in
    let saved: Value = serde_json::from_str(&fs::read_to_string(&project).unwrap()).unwrap();
    assert_eq!(saved["version"], 1);
    assert_eq!(saved["clips"].as_array().unwrap().len(), 2);
    assert_eq!(saved["clips"][0]["path"], json!(a.display().to_string()));
    assert_eq!(saved["clips"][0]["speed"], 1.0);
    assert_eq!(saved["clips"][1]["seconds"], 1.0);
    assert_eq!(saved["transitions"], json!([{"after": 0, "seconds": 0.25}]));
    assert_eq!(saved["texts"][0]["text"], "hello");
    assert_eq!(saved["texts"][0]["font_size"], 48);
    assert_eq!(saved["texts"][0]["color"], "white");

    if real {
        // editor_export ran the merge/xfade pipeline and logged the result
        let export = content(by_id(&replies, 8));
        assert_eq!(export["preset"], "crossfade");
        assert!(out.is_file(), "missing {}", out.display());
        assert!(fs::metadata(&out).unwrap().len() > 0);
        let saved: Value = serde_json::from_str(&fs::read_to_string(&project).unwrap()).unwrap();
        assert_eq!(saved["exports"][0]["out"], json!(out.display().to_string()));
    }
}

#[test]
fn a_missing_project_starts_empty_and_is_created_by_the_first_edit() {
    let td = tempfile::tempdir().unwrap();
    let project = td.path().join("new.json");
    let clip = td.path().join("c.mp4");
    fs::write(&clip, "x").unwrap();
    assert!(!project.exists());
    let replies = session(&project, &[call(1, "editor_add_clip", json!({"path": clip, "seconds": 2.0}))]);
    assert_eq!(content(by_id(&replies, 1))["clips"], 1);
    let saved: Value = serde_json::from_str(&fs::read_to_string(&project).unwrap()).unwrap();
    assert_eq!(saved["version"], 1);
    assert_eq!(saved["clips"].as_array().unwrap().len(), 1);
}

//! `editor-mcp`: an MCP server over stdio that edits an editor project file.
//!
//! The transport is the MCP stdio one: newline-delimited JSON-RPC 2.0 messages on stdin and
//! stdout, no network listener. The tools mutate the same project JSON the GUI timeline maps to,
//! so a local model can drive the editor from outside without a running GUI.

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use local_llm_media::editor::{Clip, EditorProject, Export, Text};
use local_llm_media::text::TextAnim;

/// Protocol version answered when the client does not ask for one.
pub const PROTOCOL: &str = "2024-11-05";
/// Name the server reports in `initialize`.
pub const SERVER: &str = "local-llm-editor";

/// Serves the MCP session on stdio until stdin closes.
pub fn run(project: Option<PathBuf>) -> i32 {
    let project = project.unwrap_or_else(|| PathBuf::from("editor-project.json"));
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    match serve(stdin.lock(), stdout.lock(), &project) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("[editor-mcp] ERROR: {e}");
            1
        }
    }
}

/// The transport loop: one JSON-RPC message per input line, one response line per request.
pub fn serve<R: BufRead, W: Write>(input: R, mut output: W, project: &Path) -> std::io::Result<()> {
    for line in input.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(response) = handle_line(&line, project) {
            serde_json::to_writer(&mut output, &response)?;
            output.write_all(b"\n")?;
            output.flush()?;
        }
    }
    Ok(())
}

/// Handles one line: `None` for notifications and client responses, a JSON-RPC reply otherwise.
pub fn handle_line(line: &str, project: &Path) -> Option<Value> {
    if line.trim().is_empty() {
        return None;
    }
    let message: Value = match serde_json::from_str(line) {
        Ok(message) => message,
        Err(e) => return Some(error(Value::Null, -32700, format!("parse error: {e}"))),
    };
    let method = message.get("method").and_then(Value::as_str)?;
    // Notifications carry no id and get no reply; none of the methods here need one.
    let id = message.get("id")?.clone();
    let params = message.get("params").cloned().unwrap_or(Value::Null);
    Some(match dispatch(method, &params, project) {
        Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
        Err(e) => error(id, e.code, e.message),
    })
}

fn dispatch(method: &str, params: &Value, project: &Path) -> Result<Value, RpcError> {
    match method {
        "initialize" => Ok(json!({
            "protocolVersion": params.get("protocolVersion").and_then(Value::as_str).unwrap_or(PROTOCOL),
            "capabilities": {"tools": {}},
            "serverInfo": {"name": SERVER, "version": env!("CARGO_PKG_VERSION")},
            "instructions": "Edits an editor project file (clips, crossfades, text overlays) and can export the timeline with ffmpeg."
        })),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({"tools": tool_defs()})),
        "tools/call" => call_tool(params, project),
        "shutdown" => Ok(Value::Null),
        _ => Err(RpcError::new(-32601, format!("method not found: {method}"))),
    }
}

/// The four editor tools with their JSON schemas.
pub fn tool_defs() -> Value {
    json!([
        {
            "name": "editor_add_clip",
            "description": "Add a video clip to the editor project. The length is probed from the file when seconds is omitted.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": {"type": "string", "description": "Media file to add"},
                    "seconds": {"type": "number", "description": "Clip length in seconds (default: probed from the file, else 5)"}
                },
                "required": ["path"],
                "additionalProperties": false
            }
        },
        {
            "name": "editor_set_transition",
            "description": "Set the crossfade after clip `after` (0-based). It must fit in half of the shorter neighbour.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "after": {"type": "integer", "minimum": 0, "description": "Index of the clip before the fade"},
                    "seconds": {"type": "number", "exclusiveMinimum": 0, "description": "Crossfade length in seconds"}
                },
                "required": ["after", "seconds"],
                "additionalProperties": false
            }
        },
        {
            "name": "editor_add_text",
            "description": "Add a timed text overlay. x/y are pixels from the top-left.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "text": {"type": "string"},
                    "start": {"type": "number", "minimum": 0},
                    "end": {"type": "number"},
                    "x": {"type": "integer", "default": 40},
                    "y": {"type": "integer", "default": 40},
                    "font_size": {"type": "integer", "default": 48},
                    "color": {"type": "string", "default": "white"}
                },
                "required": ["text", "start", "end"],
                "additionalProperties": false
            }
        },
        {
            "name": "editor_export",
            "description": "Export the project with the merge/xfade pipeline. Only clips with media are rendered; text overlays are not burned in.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "out": {"type": "string", "description": "Output file (or folder)"},
                    "preset": {"type": "string", "enum": ["cut", "crossfade"], "description": "Fade style (default: crossfade when the project has transitions)"}
                },
                "required": ["out"],
                "additionalProperties": false
            }
        }
    ])
}

fn call_tool(params: &Value, project_path: &Path) -> Result<Value, RpcError> {
    let name = params.get("name").and_then(Value::as_str).ok_or_else(|| RpcError::invalid("missing tool name"))?;
    let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
    if !args.is_object() {
        return Err(RpcError::invalid("arguments must be an object"));
    }
    let mut project = EditorProject::load(project_path).map_err(RpcError::server)?;

    match name {
        "editor_add_clip" => {
            let path = PathBuf::from(required_str(&args, "path")?);
            if !path.is_file() {
                return Err(RpcError::invalid(format!("not a file: {}", path.display())));
            }
            let mut clip = Clip::new(path);
            if let Some(seconds) = optional_f32(&args, "seconds")? {
                if !seconds.is_finite() || seconds <= 0.0 {
                    return Err(RpcError::invalid(format!("seconds must be > 0, got {seconds}")));
                }
                clip.seconds = seconds;
            }
            let clip_name = clip.name.clone();
            let index = project.add_clip(clip).map_err(RpcError::invalid)?;
            project.save(project_path).map_err(RpcError::server)?;
            Ok(tool_result(state(&project, json!({"clip": index, "name": clip_name}))))
        }
        "editor_set_transition" => {
            let after = required_index(&args, "after")?;
            let seconds = required_f32(&args, "seconds")?;
            project.set_transition(after, seconds).map_err(RpcError::invalid)?;
            project.save(project_path).map_err(RpcError::server)?;
            Ok(tool_result(state(&project, json!({"after": after, "fade": seconds}))))
        }
        "editor_add_text" => {
            let text = Text {
                text: required_str(&args, "text")?,
                start: required_f32(&args, "start")?,
                end: required_f32(&args, "end")?,
                x: optional_i32(&args, "x")?.unwrap_or(40),
                y: optional_i32(&args, "y")?.unwrap_or(40),
                font_size: optional_u32(&args, "font_size")?.unwrap_or(48),
                color: args.get("color").and_then(Value::as_str).unwrap_or("white").to_string(),
                anim: TextAnim::Fade,
            };
            let index = project.add_text(text).map_err(RpcError::invalid)?;
            project.save(project_path).map_err(RpcError::server)?;
            Ok(tool_result(state(&project, json!({"text": index}))))
        }
        "editor_export" => {
            let out = PathBuf::from(required_str(&args, "out")?);
            let requested = args.get("preset").and_then(Value::as_str).unwrap_or("").to_string();
            match project.export(&out, &requested) {
                Ok(written) => {
                    let preset = if requested.is_empty() {
                        if project.transitions.is_empty() { "cut" } else { "crossfade" }
                    } else {
                        &requested
                    };
                    project.record_export(Export { out: written.clone(), preset: preset.to_string() });
                    project.save(project_path).map_err(RpcError::server)?;
                    Ok(tool_result(state(&project, json!({"out": written.display().to_string(), "preset": preset}))))
                }
                Err(e) => Ok(tool_error(e)),
            }
        }
        other => Err(RpcError::new(-32602, format!("unknown tool: {other}"))),
    }
}

/// The project summary flattened into one JSON object, plus tool-specific fields.
fn state(project: &EditorProject, extra: Value) -> Value {
    let mut value = serde_json::to_value(project.summary()).unwrap_or_else(|_| json!({}));
    if let (Some(map), Some(extra)) = (value.as_object_mut(), extra.as_object()) {
        for (key, field) in extra {
            map.insert(key.clone(), field.clone());
        }
    }
    value
}

fn tool_result(value: Value) -> Value {
    json!({"content": [{"type": "text", "text": value.to_string()}], "isError": false})
}

fn tool_error(message: String) -> Value {
    json!({"content": [{"type": "text", "text": message}], "isError": true})
}

fn error(id: Value, code: i64, message: impl Into<String>) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message.into()}})
}

#[derive(Debug)]
pub struct RpcError {
    pub code: i64,
    pub message: String,
}

impl RpcError {
    pub fn new(code: i64, message: impl Into<String>) -> Self {
        Self { code, message: message.into() }
    }

    /// Invalid params: bad or missing tool arguments, unknown tools.
    pub fn invalid(message: impl Into<String>) -> Self {
        Self::new(-32602, message)
    }

    /// A server-side failure: the project file cannot be read or written.
    pub fn server(message: impl Into<String>) -> Self {
        Self::new(-32000, message)
    }
}

fn required_str(args: &Value, key: &str) -> Result<String, RpcError> {
    match args.get(key).and_then(Value::as_str) {
        Some(s) if !s.trim().is_empty() => Ok(s.to_string()),
        Some(_) => Err(RpcError::invalid(format!("{key} must not be empty"))),
        None => Err(RpcError::invalid(format!("missing required argument {key}"))),
    }
}

fn required_f32(args: &Value, key: &str) -> Result<f32, RpcError> {
    optional_f32(args, key)?.ok_or_else(|| RpcError::invalid(format!("missing required argument {key}")))
}

fn optional_f32(args: &Value, key: &str) -> Result<Option<f32>, RpcError> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v.as_f64().map(|n| Some(n as f32)).ok_or_else(|| RpcError::invalid(format!("{key} must be a number"))),
    }
}

fn required_index(args: &Value, key: &str) -> Result<usize, RpcError> {
    match args.get(key).and_then(Value::as_u64) {
        Some(n) => usize::try_from(n).map_err(|_| RpcError::invalid(format!("{key} is too large"))),
        None => Err(RpcError::invalid(format!("{key} must be a non-negative integer"))),
    }
}

fn optional_i32(args: &Value, key: &str) -> Result<Option<i32>, RpcError> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v.as_i64().and_then(|n| i32::try_from(n).ok()).map(Some).ok_or_else(|| RpcError::invalid(format!("{key} must be an integer"))),
    }
}

fn optional_u32(args: &Value, key: &str) -> Result<Option<u32>, RpcError> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v.as_u64().and_then(|n| u32::try_from(n).ok()).map(Some).ok_or_else(|| RpcError::invalid(format!("{key} must be a positive integer"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initialize_reports_the_editor_capabilities() {
        let td = tempfile::tempdir().unwrap();
        let reply = handle_line(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05"}}"#, &td.path().join("p.json")).unwrap();
        assert_eq!(reply["id"], 1);
        assert_eq!(reply["result"]["protocolVersion"], "2024-11-05");
        assert_eq!(reply["result"]["serverInfo"]["name"], SERVER);
        assert!(reply["result"]["capabilities"]["tools"].is_object());
    }

    #[test]
    fn notifications_and_client_responses_get_no_reply() {
        let td = tempfile::tempdir().unwrap();
        let project = td.path().join("p.json");
        assert!(handle_line(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#, &project).is_none());
        assert!(handle_line(r#"{"jsonrpc":"2.0","id":7,"result":{}}"#, &project).is_none());
        assert!(handle_line("", &project).is_none());
    }

    #[test]
    fn bad_json_and_unknown_methods_are_errors() {
        let td = tempfile::tempdir().unwrap();
        let project = td.path().join("p.json");
        let reply = handle_line("{nope", &project).unwrap();
        assert_eq!(reply["error"]["code"], -32700);
        assert_eq!(reply["id"], Value::Null);
        let reply = handle_line(r#"{"jsonrpc":"2.0","id":"a","method":"nope"}"#, &project).unwrap();
        assert_eq!(reply["id"], "a");
        assert_eq!(reply["error"]["code"], -32601);
    }

    #[test]
    fn tools_list_has_the_four_editor_tools() {
        let td = tempfile::tempdir().unwrap();
        let reply = handle_line(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#, &td.path().join("p.json")).unwrap();
        let names: Vec<&str> = reply["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["editor_add_clip", "editor_set_transition", "editor_add_text", "editor_export"]);
        for tool in reply["result"]["tools"].as_array().unwrap() {
            assert_eq!(tool["inputSchema"]["type"], "object");
        }
    }

    #[test]
    fn bad_arguments_are_mcp_errors_and_never_panic() {
        let td = tempfile::tempdir().unwrap();
        let project = td.path().join("p.json");
        let call = |args: &str| handle_line(&format!(r#"{{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{args}}}"#), &project).unwrap();
        for args in [
            r#"{"name":"nope","arguments":{}}"#,
            r#"{"name":"editor_add_clip","arguments":{}}"#,
            r#"{"name":"editor_add_clip","arguments":{"path":"C:/definitely/not/here.mp4"}}"#,
            r#"{"name":"editor_set_transition","arguments":{"after":0,"seconds":0.5}}"#,
            r#"{"name":"editor_add_text","arguments":{"text":"x","start":2,"end":1}}"#,
            r#"{"name":"editor_add_text","arguments":"not-an-object"}"#,
        ] {
            let reply = call(args);
            assert_eq!(reply["error"]["code"], -32602, "{args}: {reply}");
        }
        // A failing export is a tool error (isError), not a protocol error.
        let reply = call(r#"{"name":"editor_export","arguments":{"out":"x.mp4"}}"#);
        assert_eq!(reply["result"]["isError"], true, "{reply}");
        // Nothing was written for a rejected call.
        assert!(!project.exists());
    }
}

# Editor MCP

**CLI:** `local-llm-tools editor-mcp --project <file>` · **Rust:** `src/services/tools/src/editor_mcp.rs` ·
**Project model:** `src/services/media/src/editor.rs` · **Models:** none

An [MCP](https://modelcontextprotocol.io) server over **stdio** that lets a local AI model
(OpenCode, Pi, or any MCP client) drive the video editor from outside. It speaks JSON-RPC 2.0,
one message per line, on stdin/stdout - there is no network listener, so it is local and only
reachable by the process that started it.

The server edits an **editor project file** (JSON): the same format the GUI timeline maps to
(`app::project_from_timeline` / `app::timeline_from_project`). It does not need a running GUI.

## Project file

```json
{
  "version": 1,
  "clips": [
    { "path": "C:/video/a.mp4", "name": "a.mp4", "seconds": 4.0, "speed": 1.0, "muted": false },
    { "path": "C:/video/b.mp4", "name": "b.mp4", "seconds": 6.0, "speed": 1.0, "muted": false }
  ],
  "transitions": [{ "after": 0, "seconds": 0.5 }],
  "texts": [{ "text": "Hello", "start": 0.0, "end": 2.5, "x": 40, "y": 40, "font_size": 48, "color": "white" }],
  "exports": [{ "out": "C:/video/final.mp4", "preset": "crossfade" }]
}
```

| Field | Default | Meaning |
|---|---|---|
| `version` | `1` | project format version; a newer file is refused |
| `clips[].path` | empty | media file; empty is a placeholder block (as in the GUI) |
| `clips[].name` | empty | display name, filled from the file name by `editor_add_clip` |
| `clips[].seconds` | `5` | timeline length |
| `clips[].speed`, `clips[].muted` | `1`, `false` | kept for the GUI; the export does not apply them |
| `transitions[].after` | `0` | crossfade after this clip index (0-based) |
| `transitions[].seconds` | `0` | fade length, at most half of the shorter neighbour |
| `texts[]` | - | `text`, `start`, `end`, `x`, `y` (pixels), `font_size`, `color` |
| `exports[]` | - | log of finished exports: `out`, `preset` |

Every field has a serde default, so `{}` is a valid empty project. A missing file is treated as
an empty project; the first edit creates it. Saves are atomic (temp file + rename).

## Tools

| Tool | Arguments | Effect |
|---|---|---|
| `editor_add_clip` | `path` (required), `seconds` | appends a clip; the length is probed with ffprobe when omitted |
| `editor_set_transition` | `after`, `seconds` | sets/replaces the crossfade after clip `after` |
| `editor_add_text` | `text`, `start`, `end`, `x`, `y`, `font_size`, `color` | appends a text overlay (`x`/`y` default 40, size 48, white) |
| `editor_export` | `out` (required), `preset` (`cut` or `crossfade`) | renders the timeline with ffmpeg and logs the export |

Every successful call returns a text content block with the new state:

```json
{ "clips": 2, "transitions": 1, "texts": 1, "exports": 0, "seconds": 9.5 }
```

`editor_export` adds `out` and `preset`, `editor_add_clip` adds `clip` (index) and `name`, the
other two add the index they touched.

## Export

`editor_export` runs the existing merge/xfade pipeline (`local_llm_media::merge`) over the clips
that have a media path:

- at least two media clips are required, and every file must exist;
- the output is always re-encoded (normalized to 1920x1080, 30 fps, AAC audio);
- `preset` is `cut` (hard cuts) or `crossfade`; when omitted it is `crossfade` if the project has
  transitions and `cut` otherwise;
- the pipeline takes **one** fade length for all joins, so per-gap transitions are collapsed to
  the shortest one. A gap without a transition still fades when something else fades;
- **text overlays are not burned in** - the export is the cut. Speed and mute are not applied
  either; they stay in the project for the GUI;
- `out` may be a file or a folder; the resolved file path is what gets logged in `exports`.

## Register it in an MCP client

Build the CLI first (`cargo build -p local-llm-tools` from `src/`), then point a client at the
binary. OpenCode (`opencode.json`):

```json
{
  "mcp": {
    "servers": {
      "editor": {
        "type": "local",
        "command": [
          "C:/dev/local-llm/src/target/release/local-llm-tools.exe",
          "editor-mcp",
          "--project",
          "C:/work/my-video/editor.json"
        ]
      }
    }
  }
}
```

A generic stdio client (Claude Desktop style, Pi, ...):

```json
{
  "mcpServers": {
    "editor": {
      "command": "C:/dev/local-llm/src/target/release/local-llm-tools.exe",
      "args": ["editor-mcp", "--project", "C:/work/my-video/editor.json"]
    }
  }
}
```

Without `--project` the server uses `editor-project.json` in its working directory.

## Example session

One JSON message per line (the `initialize` reply is shortened):

```text
--> {"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"demo","version":"0"}}}
<-- {"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2024-11-05","capabilities":{"tools":{}},"serverInfo":{"name":"local-llm-editor","version":"0.1.0"}}}
--> {"jsonrpc":"2.0","method":"notifications/initialized"}
--> {"jsonrpc":"2.0","id":2,"method":"tools/list"}
--> {"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"editor_add_clip","arguments":{"path":"C:/video/a.mp4"}}}
--> {"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"editor_add_clip","arguments":{"path":"C:/video/b.mp4","seconds":3}}}
--> {"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"editor_set_transition","arguments":{"after":0,"seconds":0.5}}}
--> {"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"editor_add_text","arguments":{"text":"Intro","start":0,"end":2}}}
--> {"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"editor_export","arguments":{"out":"C:/video/final.mp4"}}}
<-- {"jsonrpc":"2.0","id":7,"result":{"content":[{"type":"text","text":"{\"clips\":2,\"transitions\":1,\"texts\":1,\"exports\":1,\"seconds\":4.0,\"out\":\"C:/video/final.mp4\",\"preset\":\"crossfade\"}"}],"isError":false}}
```

## Errors

Bad input never panics the server:

| Case | Reply |
|---|---|
| malformed JSON line | JSON-RPC error `-32700` |
| unknown method | JSON-RPC error `-32601` |
| unknown tool, missing/invalid arguments, bad clip path, transition out of range | JSON-RPC error `-32602` |
| unreadable/unwritable project file | JSON-RPC error `-32000` |
| export failed (ffmpeg error, too few clips, ...) | tool result with `"isError": true` |

Notifications (`notifications/initialized`, ...) get no reply, as the MCP spec says.

## Tests

`src/services/tools/tests/editor_mcp.rs` starts the real binary and scripts a full session
(initialize -> tools/list -> two clips -> transition -> text -> invalid call -> export), then
checks the JSON replies and the project file. The export half is skipped when ffmpeg is not on
`PATH`. Unit tests in `editor_mcp.rs` cover the protocol edge cases, `editor.rs` covers the
project model and `text.rs`/`xfade.rs` cover the transition and text builders.

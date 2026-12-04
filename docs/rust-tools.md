# Rust Tools

`src/tools/` contains `local-llm-tools`, a small Rust CLI for workflow services that benefit from fast, dependency-light execution.

## Commands

```bat
local-llm-tools.exe run <script> -- [args...]
local-llm-tools.exe start-comfyui
local-llm-tools.exe paths
local-llm-tools.exe asset-scan --scan-dir assets --out assets/out
local-llm-tools.exe media-qa --input video.mp4 --out qa/out
local-llm-tools.exe chapters --input video.mp4 --out chapters/out
local-llm-tools.exe gallery --scan-dir assets/out --out gallery/out
```

```bat
cargo run --manifest-path src/tools/Cargo.toml -- asset-scan --scan-dir assets --out assets/out
cargo run --manifest-path src/tools/Cargo.toml -- media-qa --input video.mp4 --out qa/out
cargo run --manifest-path src/tools/Cargo.toml -- chapters --input video.mp4 --out chapters/out
cargo run --manifest-path src/tools/Cargo.toml -- gallery --scan-dir assets/out --out gallery/out
```

## GUI/CLI integration

The Python workflow scripts for asset scan, gallery, media QA, and chapters prefer the compiled Rust binary when present at `src/tools/target/release/local-llm-tools.exe` or `src/tools/target/debug/local-llm-tools.exe`, and fall back to Python otherwise. This means GUI flow runs and CLI bat/script invocations use the Rust service automatically after building it.

## Tests

```bat
cargo test --manifest-path src/tools/Cargo.toml
ComfyUI_windows_portable\python_embeded\python.exe -m unittest discover -s tests -v
```

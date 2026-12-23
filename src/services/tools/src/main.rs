use std::path::PathBuf;

use clap::{Parser, Subcommand};

mod admin;
mod cli;
mod editor_mcp;
mod paths_cmd;
mod run;
mod start_comfyui;

#[derive(Parser)]
#[command(name = "local-llm-tools", version, about = "Rust services for local-llm workflows")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Cut a section out of a video
    Trim(cli::Trim),
    /// Join videos in order
    Merge(cli::Merge),
    /// Change speed, reverse or boomerang a video
    Speed(cli::Speed),
    /// Resize, crop, rotate, flip or pad a video
    Transform(cli::Transform),
    /// Extract frames, optionally as a contact sheet
    Extract(cli::Extract),
    /// Put two videos side by side or stacked
    Compare(cli::Compare),
    /// Build a slideshow from images
    Slideshow(cli::Slideshow),
    /// Export social media formats with captions/title/brand
    Social(cli::Social),
    /// Add text, an image/logo overlay or a watermark
    Overlay(cli::Overlay),
    /// Adjust color, fades, vignette or grayscale
    Adjust(cli::Adjust),
    /// Mix voiceover, music bed and SFX with ducking and fades
    AudioMix(cli::AudioMix),
    /// Probe media and write a QA report
    MediaQa(cli::Qa),
    /// Detect chapters from scenes and silences
    Chapters(cli::Chapters),
    /// Build a media gallery (HTML + JSON)
    Gallery(cli::Gallery),
    /// Scan assets into tagged manifests
    AssetScan(cli::Assets),
    /// Serve the editor project over MCP (stdio JSON-RPC)
    EditorMcp {
        /// Editor project file (JSON); created on first edit
        #[arg(long)]
        project: Option<PathBuf>,
    },
    /// Run a workflow Python script with the repo env resolved
    Run(run::Args),
    /// Start ComfyUI with the repo model env
    StartComfyui(start_comfyui::Args),
    /// Print resolved repo/model paths
    Paths(paths_cmd::Args),
    /// Run repo setup (installs deps/ComfyUI/config)
    Setup,
    /// Download all models
    DownloadAll,
    /// Run the OpenCode wrapper server
    OpencodeWrap { model: Option<String> },
    /// Run the release flow (patch/minor/major/X.Y.Z)
    Release { bump: Option<String> },
}

fn done(result: Result<PathBuf, String>, tag: &str) -> i32 {
    match result {
        Ok(p) => { println!("[{tag}] wrote {}", p.display()); 0 }
        Err(e) => { eprintln!("[{tag}] ERROR: {e}"); 1 }
    }
}

fn main() {
    let cli = Cli::parse();
    let code = match cli.cmd {
        Cmd::Trim(a) => done(local_llm_media::trim::run(&a.into()), "trim"),
        Cmd::Merge(a) => done(local_llm_media::merge::run(&a.into()), "merge"),
        Cmd::Speed(a) => done(local_llm_media::speed::run(&a.into()), "speed"),
        Cmd::Transform(a) => done(local_llm_media::transform::run(&a.into()), "transform"),
        Cmd::Extract(a) => done(local_llm_media::extract::run(&a.into()), "extract"),
        Cmd::Compare(a) => done(local_llm_media::compare::run(&a.into()), "compare"),
        Cmd::Slideshow(a) => done(local_llm_media::slideshow::run(&a.into()), "slideshow"),
        Cmd::Social(a) => done(local_llm_media::social::run(&a.into()), "social"),
        Cmd::Overlay(a) => done(local_llm_media::overlay::run(&a.into()), "overlay"),
        Cmd::Adjust(a) => done(local_llm_media::adjust::run(&a.into()), "adjust"),
        Cmd::AudioMix(a) => done(local_llm_media::audio::run(&a.into()), "audio-mix"),
        Cmd::Gallery(a) => done(local_llm_media::gallery::run(&a.into()), "gallery"),
        Cmd::AssetScan(a) => done(local_llm_media::assets::run(&a.into()), "assets"),
        Cmd::Chapters(a) => done(local_llm_media::chapters::run(&a.into()), "chapters"),
        Cmd::EditorMcp { project } => editor_mcp::run(project),
        Cmd::MediaQa(a) => match local_llm_media::qa::run(&a.into()) {
            Ok((path, ok)) => { println!("[qa] wrote {}", path.display()); if ok { 0 } else { 1 } }
            Err(e) => { eprintln!("[qa] ERROR: {e}"); 2 }
        },
        Cmd::Run(a) => run::run(a),
        Cmd::StartComfyui(a) => start_comfyui::run(a),
        Cmd::Paths(a) => paths_cmd::run(a),
        Cmd::Setup => admin::setup(),
        Cmd::DownloadAll => admin::download_all(),
        Cmd::OpencodeWrap { model } => admin::opencode_wrap(model),
        Cmd::Release { bump } => admin::release(bump.unwrap_or_else(|| "patch".into())),
    };
    std::process::exit(code);
}

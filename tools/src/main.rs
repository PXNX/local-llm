use clap::{Parser, Subcommand};

mod asset_scan;
mod chapters;
mod env;
mod gallery;
mod media_qa;
mod paths_cmd;
mod run;
mod video;
mod start_comfyui;

#[derive(Parser)]
#[command(name="local-llm-tools", version, about="Rust services for local-llm workflows")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Scan assets and write manifest
    AssetScan(asset_scan::Args),
    /// Probe media files and write QA report
    MediaQa(media_qa::Args),
    /// Detect chapters from scene/silence
    Chapters(chapters::Args),
    /// Build media gallery manifest and HTML
    Gallery(gallery::Args),
    /// Run a workflow Python script with repo env resolved
    Run(run::Args),
    /// Start ComfyUI with repo model env
    StartComfyui(start_comfyui::Args),
    /// Print resolved repo/model paths
    Paths(paths_cmd::Args),
    /// Trim/cut a video
    Trim(video::TrimArgs),
}

fn main() {
    let cli = Cli::parse();
    let code = match cli.cmd {
        Cmd::AssetScan(a) => asset_scan::run(a),
        Cmd::MediaQa(a) => media_qa::run(a),
        Cmd::Chapters(a) => chapters::run(a),
        Cmd::Gallery(a) => gallery::run(a),
        Cmd::Run(a) => run::run(a),
        Cmd::StartComfyui(a) => start_comfyui::run(a),
        Cmd::Paths(a) => paths_cmd::run(a),
        Cmd::Trim(a) => video::trim(a),
    };
    std::process::exit(code);
}

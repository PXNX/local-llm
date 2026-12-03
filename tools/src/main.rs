use clap::{Parser, Subcommand};

mod asset_scan;
mod chapters;
mod gallery;
mod media_qa;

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
}

fn main() {
    let cli = Cli::parse();
    let code = match cli.cmd {
        Cmd::AssetScan(a) => asset_scan::run(a),
        Cmd::MediaQa(a) => media_qa::run(a),
        Cmd::Chapters(a) => chapters::run(a),
        Cmd::Gallery(a) => gallery::run(a),
    };
    std::process::exit(code);
}

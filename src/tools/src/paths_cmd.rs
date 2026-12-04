use std::path::PathBuf;

use clap::Args as ClapArgs;
use local_llm_core::Repo;

#[derive(ClapArgs, Debug, Clone)]
pub struct Args {}

pub fn run(_args: Args) -> i32 {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let Some(repo) = Repo::discover_from(&cwd).or_else(|| Repo::discover(None)) else {
        eprintln!("[paths] ERROR: could not find the local-llm checkout");
        return 2;
    };
    let models = repo.models_dir();
    println!("root={}", repo.root.display());
    println!("models_dir={}", models.display());
    println!("python={}", repo.python().display());
    println!("comfy={}", repo.comfy().display());
    println!("ollama_models={}", models.join("ollama").display());
    println!("hf_home={}", models.join("huggingface").display());
    println!("torch_home={}", models.join("torch").display());
    0
}

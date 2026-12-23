use std::path::PathBuf;

use clap::Args as ClapArgs;
use local_llm_core::Repo;

#[derive(ClapArgs, Debug, Clone)]
pub struct Args {
    /// GUI mode: the caller handles the window, no pause at the end
    #[arg(long, default_value_t = false)]
    pub gui: bool,
}

pub fn run(_args: Args) -> i32 {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let Some(repo) = Repo::discover_from(&cwd).or_else(|| Repo::discover(None)) else {
        eprintln!("[start-comfyui] ERROR: could not find the local-llm checkout");
        return 2;
    };
    let python = repo.python();
    let main_py = repo.comfy().join("main.py");
    if !python.exists() { eprintln!("[start-comfyui] ERROR: missing {}", python.display()); return 2; }
    if !main_py.exists() { eprintln!("[start-comfyui] ERROR: missing {}", main_py.display()); return 2; }
    let mut cmd = repo.comfy_command();
    match cmd.status() {
        Ok(s) if s.success() => 0,
        Ok(s) => { eprintln!("[start-comfyui] ERROR: {s}"); 1 }
        Err(e) => { eprintln!("[start-comfyui] ERROR: {e}"); 2 }
    }
}

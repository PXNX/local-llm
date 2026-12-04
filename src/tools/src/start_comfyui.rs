use std::path::PathBuf;
use std::process::Command;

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
    let comfy = repo.comfy_portable();
    let python = comfy.join("python_embeded").join("python.exe");
    let main_py = comfy.join("ComfyUI").join("main.py");
    let config = repo.root.join("config").join("comfyui-old-models.yaml");
    if !python.exists() { eprintln!("[start-comfyui] ERROR: missing {}", python.display()); return 2; }
    if !main_py.exists() { eprintln!("[start-comfyui] ERROR: missing {}", main_py.display()); return 2; }
    let mut cmd = Command::new(&python);
    cmd.arg("-s").arg(&main_py)
        .arg("--windows-standalone-build")
        .arg("--lowvram")
        .arg("--models-directory").arg(repo.models_dir())
        .arg("--extra-model-paths-config").arg(&config)
        .current_dir(&comfy);
    repo.apply_env(&mut cmd);
    match cmd.status() {
        Ok(s) if s.success() => 0,
        Ok(s) => { eprintln!("[start-comfyui] ERROR: {s}"); 1 }
        Err(e) => { eprintln!("[start-comfyui] ERROR: {e}"); 2 }
    }
}

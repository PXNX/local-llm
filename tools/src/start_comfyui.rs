use clap::Args as ClapArgs;
use std::process::Command;

#[derive(ClapArgs, Debug, Clone)]
pub struct Args {
    /// GUI mode: exit without pause behavior (caller handles)
    #[arg(long, default_value_t = false)]
    pub gui: bool,
}

pub fn run(_args: Args) -> i32 {
    let cwd = std::env::current_dir().unwrap_or_else(|_| ".".into());
    let env = match crate::env::resolve(&cwd) {
        Ok(e) => e,
        Err(e) => { eprintln!("[start-comfyui] ERROR: {e}"); return 2; }
    };
    let comfy = env.root.join("ComfyUI_windows_portable");
    let python = comfy.join("python_embeded").join("python.exe");
    let main_py = comfy.join("ComfyUI").join("main.py");
    let config = env.root.join("config").join("comfyui-old-models.yaml");
    if !python.exists() { eprintln!("[start-comfyui] ERROR: missing {}", python.display()); return 2; }
    if !main_py.exists() { eprintln!("[start-comfyui] ERROR: missing {}", main_py.display()); return 2; }
    let mut cmd = Command::new(&python);
    cmd.arg("-s").arg(&main_py)
        .arg("--windows-standalone-build")
        .arg("--lowvram")
        .arg("--models-directory").arg(&env.models_dir)
        .arg("--extra-model-paths-config").arg(&config)
        .current_dir(&comfy);
    crate::env::apply_models_env(&mut cmd, &env);
    let status = match cmd.status() {
        Ok(s) => s,
        Err(e) => { eprintln!("[start-comfyui] ERROR: {e}"); return 2; }
    };
    status.code().unwrap_or(1)
}

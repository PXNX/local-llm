use std::path::PathBuf;
use std::process::Command;

use clap::Args as ClapArgs;
use local_llm_core::Repo;

#[derive(ClapArgs, Debug, Clone)]
pub struct Args {
    /// Python script path relative to the repo root (e.g. workflows/trim/trim_video.py)
    pub script: String,
    /// Arguments passed to the script
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    pub args: Vec<String>,
}

pub fn run(args: Args) -> i32 {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let Some(repo) = Repo::discover_from(&cwd).or_else(|| Repo::discover(None)) else {
        eprintln!("[run] ERROR: could not find the local-llm checkout");
        return 2;
    };
    let script = repo.script(&args.script);
    if !script.exists() {
        eprintln!("[run] ERROR: script not found: {}", script.display());
        return 2;
    }
    let python = repo.python();
    if !python.exists() {
        eprintln!("[run] ERROR: python not found: {}", python.display());
        return 2;
    }
    let mut cmd = Command::new(&python);
    cmd.arg("-s").arg(&script).args(&args.args).current_dir(&repo.root);
    cmd.env("PYTHONUTF8", "1").env("PYTHONIOENCODING", "utf-8").env("PYTHONUNBUFFERED", "1");
    repo.apply_env(&mut cmd);
    match cmd.status() {
        Ok(s) if s.success() => 0,
        Ok(s) => { eprintln!("[run] ERROR: {s}"); 1 }
        Err(e) => { eprintln!("[run] ERROR: could not start python: {e}"); 2 }
    }
}

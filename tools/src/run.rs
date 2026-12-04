use clap::Args as ClapArgs;
use std::path::PathBuf;
use std::process::Command;

#[derive(ClapArgs, Debug, Clone)]
pub struct Args {
    /// Python script path relative to repo root (e.g. trim/trim_video.py)
    pub script: String,
    /// Arguments passed to the script
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    pub args: Vec<String>,
}

pub fn run(args: Args) -> i32 {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let env = match crate::env::resolve(&cwd) {
        Ok(e) => e,
        Err(e) => { eprintln!("[run] ERROR: {e}"); return 2; }
    };
    let script = env.root.join(&args.script);
    if !script.exists() {
        eprintln!("[run] ERROR: script not found: {}", script.display());
        return 2;
    }
    if !env.python.exists() {
        eprintln!("[run] ERROR: python not found: {}", env.python.display());
        return 2;
    }
    let mut cmd = Command::new(&env.python);
    cmd.arg("-s").arg(&script);
    // skip leading "--" if present
    let mut pass = args.args.clone();
    if pass.first().map(|s| s.as_str()) == Some("--") { pass.remove(0); }
    cmd.args(pass);
    cmd.current_dir(&env.root);
    crate::env::apply_models_env(&mut cmd, &env);
    let status = match cmd.status() {
        Ok(s) => s,
        Err(e) => { eprintln!("[run] ERROR: failed to start: {e}"); return 2; }
    };
    status.code().unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn args_parse_shape() {
        // compile-time/type sanity
        let a = Args { script: "x.py".into(), args: vec!["--a".into()] };
        assert_eq!(a.script, "x.py");
    }
}

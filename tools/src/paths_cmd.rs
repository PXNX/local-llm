use clap::Args as ClapArgs;
use std::path::PathBuf;

#[derive(ClapArgs, Debug, Clone)]
pub struct Args {}

pub fn run(_args: Args) -> i32 {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let env = match crate::env::resolve(&cwd) {
        Ok(e) => e,
        Err(e) => { eprintln!("[paths] ERROR: {e}"); return 2; }
    };
    println!("root={}", env.root.display());
    println!("models_dir={}", env.models_dir.display());
    println!("python={}", env.python.display());
    println!("ollama_models={}", env.models_dir.join("ollama").display());
    println!("hf_home={}", env.models_dir.join("huggingface").display());
    println!("torch_home={}", env.models_dir.join("torch").display());
    0
}

#[cfg(test)]
mod tests {
    #[test]
    fn noop() { assert_eq!(2+2,4); }
}

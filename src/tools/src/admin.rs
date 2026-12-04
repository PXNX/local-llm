use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    local_llm_core::Repo::discover_from(&exe)
        .or_else(|| local_llm_core::Repo::discover(None))
        .map(|r| r.root)
        .ok_or_else(|| "could not resolve repo root".into())
}

fn run_cmd(mut cmd: Command, what: &str) -> Result<(), String> {
    let status = cmd.status().map_err(|e| format!("{what}: {e}"))?;
    if status.success() { Ok(()) } else { Err(format!("{what} failed ({status})")) }
}

fn has_cmd(name: &str, args: &[&str]) -> bool {
    Command::new(name).args(args).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().map(|s| s.success()).unwrap_or(false)
}

pub fn setup() -> i32 {
    let root = match root(){Ok(r)=>r,Err(e)=>{eprintln!("{e}"); return 2;}};
    let py = root.join("ComfyUI_windows_portable/python_embeded/python.exe");
    println!("=== Ollama + Bun + Deno (winget)");
    if !has_cmd("winget", &["--version"]) { eprintln!("winget not found; install Ollama/Bun/Deno manually."); }
    else {
        for id in ["Ollama.Ollama","Oven-sh.Bun","DenoLand.Deno"] {
            let installed = Command::new("winget").args(["list","--id",id,"-e"]).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().map(|s|s.success()).unwrap_or(false);
            if !installed {
                let _ = run_cmd({let mut c=Command::new("winget"); c.args(["install","--id",id,"-e","--silent","--accept-package-agreements","--accept-source-agreements"]); c}, &format!("winget install {id}"));
            }
        }
    }
    println!("=== Pi coding agent");
    let bun = dirs_home().join(".bun/bin/bun.exe");
    if bun.is_file() { let _ = run_cmd({let mut c=Command::new(&bun); c.args(["install","-g","@earendil-works/pi-coding-agent"]); c}, "bun install pi"); }
    println!("=== OpenCode 2");
    let install = root.join("opencode-wrap/install-opencode2.bat"); // may be removed later; fallback handled below
    if install.is_file() { let _ = run_cmd({let mut c=Command::new("cmd"); c.arg("/C").arg(&install); c.current_dir(&root); c}, "install-opencode2"); }
    else { let _ = opencode2_install_inner(&root); }
    // env vars
    let _ = Command::new("setx").args(["OLLAMA_CONTEXT_LENGTH","32768"]).status();
    let _ = Command::new("setx").args(["OLLAMA_FLASH_ATTENTION","1"]).status();
    let _ = Command::new("setx").args(["OLLAMA_KV_CACHE_TYPE","q8_0"]).status();
    let models = std::env::var("MODELS_DIR").unwrap_or_else(|_| root.join("models").to_string_lossy().to_string());
    let _ = Command::new("setx").args(["OLLAMA_MODELS",&models]).status();
    println!("Models folder: {models}");
    println!("=== OpenCode config");
    let home = dirs_home();
    copy_if_missing(&root.join("config/opencode.json"), &home.join(".config/opencode/opencode.json"));
    let _ = std::fs::create_dir_all(home.join(".pi/agent/extensions"));
    let _ = std::fs::create_dir_all(home.join(".config/opencode/plugins"));
    for (src,dst) in [("config/pi-models.json",".pi/agent/models.json"),("config/pi-settings.json",".pi/agent/settings.json"),("config/pi-agents.md",".pi/agent/AGENTS.md")] {
        copy_if_missing(&root.join(src), &home.join(dst));
    }
    // extensions always updated
    let _ = std::fs::copy(root.join("config/pi-ollama-schema-fix.ts"), home.join(".pi/agent/extensions/ollama-schema-fix.ts"));
    let _ = std::fs::copy(root.join("config/pi-local-tools.ts"), home.join(".pi/agent/extensions/local-tools.ts"));
    let _ = std::fs::copy(root.join("config/opencode-local-tools.ts"), home.join(".config/opencode/plugins/local-tools.ts"));
    println!("=== ComfyUI portable");
    if !py.is_file() {
        let archive = root.join("ComfyUI_windows_portable_nvidia.7z");
        let url = "https://github.com/Comfy-Org/ComfyUI/releases/download/v0.37.0/ComfyUI_windows_portable_nvidia.7z";
        let ok = run_cmd({let mut c=Command::new("curl.exe"); c.args(["-L","--fail","-C","-","--retry","5","-o"]); c.arg(&archive).arg(url); c.current_dir(&root); c}, "download ComfyUI");
        if ok.is_ok() {
            let _ = run_cmd({let mut c=Command::new(r"C:\Windows\System32\tar.exe"); c.arg("-xf").arg(&archive); c.current_dir(&root); c}, "extract ComfyUI");
            let _ = std::fs::remove_file(&archive);
        } else { eprintln!("Download failed."); return 1; }
    }
    println!("=== ComfyUI custom nodes / deps");
    let nodes = root.join("ComfyUI_windows_portable/ComfyUI/custom_nodes");
    let gguf = nodes.join("ComfyUI-GGUF");
    if !gguf.is_dir() { let _ = run_cmd({let mut c=Command::new("git"); c.args(["clone","--depth","1","https://github.com/city96/ComfyUI-GGUF"]); c.arg(&gguf); c}, "clone ComfyUI-GGUF"); }
    let _ = run_cmd({let mut c=Command::new(&py); c.args(["-s","-m","pip","install","-q","--no-warn-script-location","-r"]); c.arg(gguf.join("requirements.txt")); c.args(["rembg[cpu]","vtracer","yt-dlp","scikit-learn","telethon","qrcode","imageio-ffmpeg","resvg-py","kokoro-onnx"]); c}, "pip install deps");
    let iris = nodes.join("ComfyUI-Iris3B");
    if !iris.is_dir() { let _ = run_cmd({let mut c=Command::new("git"); c.args(["clone","--depth","1","https://github.com/RealRebelAI/ComfyUI-Iris-3B"]); c.arg(&iris); c}, "clone iris"); }
    if iris.join("install_iris_source.py").is_file() { let _ = run_cmd({let mut c=Command::new(&py); c.arg(iris.join("install_iris_source.py")); c.current_dir(&iris); c}, "install iris source"); }
    let _ = run_cmd({let mut c=Command::new(&py); c.args(["-s","-m","pip","install","-q","--no-warn-script-location","omegaconf","accelerate"]); c}, "pip install iris deps");
    println!("Done.");
    0
}

fn dirs_home() -> PathBuf { std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(".")) }

fn copy_if_missing(src:&Path, dst:&Path){
    if dst.exists() { println!("Exists already: {}", dst.display()); return; }
    if let Some(p)=dst.parent(){ let _=std::fs::create_dir_all(p); }
    match std::fs::copy(src,dst){ Ok(_)=>println!("Installed {}", dst.display()), Err(e)=>eprintln!("Could not install {}: {e}", dst.display()) }
}

fn opencode2_install_inner(root:&Path) -> Result<(), String> {
    // minimal: if bun exists, clone/update and build opencode; keep simple
    let bun = dirs_home().join(".bun/bin/bun.exe");
    if !bun.is_file() { return Err("bun not found".into()); }
    let src = dirs_home().join(".opencode2-src/opencode");
    if !src.join(".git").is_dir() {
        if let Some(p)=src.parent(){ let _=std::fs::create_dir_all(p); }
        run_cmd({let mut c=Command::new("git"); c.args(["clone","--depth","1","https://github.com/anomalyco/opencode.git"]); c.arg(&src); c}, "clone opencode")?;
    } else {
        let _ = run_cmd({let mut c=Command::new("git"); c.arg("-C").arg(&src).args(["pull","--ff-only"]); c}, "pull opencode");
    }
    run_cmd({let mut c=Command::new(&bun); c.arg("install"); c.current_dir(&src); c}, "bun install")?;
    let _ = root; Ok(())
}

pub fn download_all() -> i32 {
    let root = match root(){Ok(r)=>r,Err(e)=>{eprintln!("{e}"); return 2;}};
    let ollama = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("Programs/Ollama/ollama.exe");
    // ensure server
    let _ = Command::new("curl.exe").args(["-s","-o","nul","http://127.0.0.1:11434/"]).status().map(|s| if !s.success(){ let _=Command::new(PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("Programs/Ollama/ollama app.exe")).spawn(); std::thread::sleep(std::time::Duration::from_secs(5)); });
    println!("=== Ollama models");
    for m in ["qwen3:8b","qwen3-vl:4b","gpt-oss:20b","qwen3-coder:30b"] {
        println!("--- {m}");
        let _ = run_cmd({let mut c=Command::new(&ollama); c.args(["pull",m]); c}, &format!("ollama pull {m}"));
    }
    let jb="hf.co/JetBrains/Qwen3.8-3.6-27B-blend-GGUF:IQ3_S";
    println!("--- {jb}");
    if run_cmd({let mut c=Command::new(&ollama); c.args(["pull",jb]); c}, "pull jb").is_ok() {
        let _ = run_cmd({let mut c=Command::new(&ollama); c.args(["cp",jb,"qwen3.8-blend:27b"]); c}, "cp jb");
    }
    println!("=== ComfyUI models");
    let bash = PathBuf::from(r"C:\Program Files\Git\bin\bash.exe");
    let script = root.join("download-models.sh");
    if bash.is_file() && script.is_file() {
        let _ = run_cmd({let mut c=Command::new(&bash); c.arg(script); c.current_dir(&root); c}, "download-models.sh");
    } else {
        eprintln!("Missing bash or download-models.sh");
    }
    0
}

pub fn opencode_wrap(model: Option<String>) -> i32 {
    let root = match root(){Ok(r)=>r,Err(e)=>{eprintln!("{e}"); return 2;}};
    if let Some(m)=model { unsafe { std::env::set_var("WRAP_MODEL", m); } }
    let bun = dirs_home().join(".bun/bin/bun.exe");
    let bun = if bun.is_file() { bun } else { PathBuf::from("bun") };
    let exe = dirs_home().join(".opencode2/bin/opencode.exe");
    if !exe.is_file() {
        let inst = root.join("opencode-wrap/install-opencode2.bat");
        if inst.is_file() { let _ = run_cmd({let mut c=Command::new("cmd"); c.arg("/C").arg(inst); c}, "install opencode2"); }
    }
    let status = Command::new(bun).arg(root.join("opencode-wrap/server.ts")).current_dir(&root).status();
    match status { Ok(s)=> if s.success(){0}else{1}, Err(e)=>{eprintln!("opencode-wrap: {e}"); 1} }
}

pub fn release(bump: String) -> i32 {
    let root = match root(){Ok(r)=>r,Err(e)=>{eprintln!("{e}"); return 2;}};
    let bash = PathBuf::from(r"C:\Program Files\Git\bin\bash.exe");
    let script = root.join("release.sh");
    if bash.is_file() && script.is_file() {
        let status = Command::new(bash).arg(script).arg(bump).current_dir(&root).status();
        return match status { Ok(s)=> if s.success(){0}else{1}, Err(e)=>{eprintln!("release: {e}");1} };
    }
    eprintln!("release.sh or bash not found"); 1
}

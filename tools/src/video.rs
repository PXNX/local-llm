use clap::{Args as ClapArgs, Subcommand};
use std::path::{Path, PathBuf};
use std::process::Command;

fn ffmpeg() -> Option<PathBuf> { which("ffmpeg") }
fn ffprobe() -> Option<PathBuf> { which("ffprobe") }
fn which(bin: &str) -> Option<PathBuf> {
    let p = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&p) {
        let c = dir.join(bin); if c.exists() { return Some(c); }
        #[cfg(windows)] { let e = dir.join(format!("{bin}.exe")); if e.exists() { return Some(e); } }
    }
    None
}
fn run(cmd: &mut Command) -> Result<(), String> {
    let out = cmd.output().map_err(|e| e.to_string())?;
    if out.status.success() { return Ok(()); }
    let err = String::from_utf8_lossy(&out.stderr);
    Err(err.chars().rev().take(2000).collect::<String>().chars().rev().collect())
}
fn parse_time(v: &str) -> Option<f64> {
    let v=v.trim(); if v.is_empty() { return None; }
    if v.contains(':') {
        let parts: Vec<f64> = v.split(':').filter_map(|x| x.parse().ok()).collect();
        return match parts.len() { 3=>Some(parts[0]*3600.+parts[1]*60.+parts[2]), 2=>Some(parts[0]*60.+parts[1]), _=>None };
    }
    v.parse().ok()
}

#[derive(ClapArgs, Debug, Clone)]
pub struct TrimArgs {
    #[arg(long)] pub input: PathBuf,
    #[arg(long, default_value="0")] pub start: String,
    #[arg(long, default_value="")] pub end: String,
    #[arg(long, default_value="")] pub duration: String,
    #[arg(long, default_value="accurate")] pub mode: String,
    #[arg(long)] pub out: Option<PathBuf>,
}

pub fn trim(args: TrimArgs) -> i32 { match trim_inner(args) { Ok(p)=>{ println!("[trim] wrote {}", p.display()); 0 } Err(e)=>{ eprintln!("[trim] ERROR: {e}"); 1 } } }
fn trim_inner(args: TrimArgs) -> Result<PathBuf,String> {
    let ff=ffmpeg().ok_or("ffmpeg not found")?;
    if !args.input.exists() { return Err(format!("not found: {}", args.input.display())); }
    let start=parse_time(&args.start).unwrap_or(0.0);
    let end=parse_time(&args.end);
    let mut dur=parse_time(&args.duration);
    if end.is_some() && dur.is_some() { return Err("use --end or --duration, not both".into()); }
    if let Some(e)=end { dur=Some((e-start).max(0.0)); }
    let out_dir=args.out.unwrap_or_else(|| PathBuf::from("workflows/trim/out"));
    std::fs::create_dir_all(&out_dir).map_err(|e|e.to_string())?;
    let name=args.input.file_stem().unwrap_or_default().to_string_lossy();
    let ext=args.input.extension().and_then(|s|s.to_str()).unwrap_or("mp4");
    let out=out_dir.join(format!("{name}_trim.{ext}"));
    let mut cmd=Command::new(&ff); cmd.arg("-y");
    if args.mode=="fast" {
        cmd.args(["-ss",&start.to_string()]).arg("-i").arg(&args.input);
        if let Some(d)=dur { cmd.args(["-t",&d.to_string()]); }
        cmd.args(["-c","copy","-movflags","+faststart"]).arg(&out);
    } else {
        cmd.arg("-i").arg(&args.input).args(["-ss",&start.to_string()]);
        if let Some(d)=dur { cmd.args(["-t",&d.to_string()]); }
        cmd.args(["-c:v","libx264","-preset","medium","-crf","18","-c:a","aac","-movflags","+faststart"]).arg(&out);
    }
    run(&mut cmd)?; Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn parse_time_secs() { assert_eq!(parse_time("12.5"), Some(12.5)); }
    #[test] fn parse_time_hms() { assert_eq!(parse_time("01:02:03"), Some(3723.0)); }
    #[test] fn parse_time_empty() { assert_eq!(parse_time(""), None); }
}

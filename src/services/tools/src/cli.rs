//! Command-line surface. Each subcommand maps onto a plain `local_llm_media::Options` struct so
//! the same code runs from the CLI, the GUI and tests.

use std::path::PathBuf;

use clap::Args as ClapArgs;

#[derive(ClapArgs, Debug, Clone)]
pub struct Trim {
    #[arg(long)]
    pub input: PathBuf,
    #[arg(long, default_value = "0")]
    pub start: String,
    #[arg(long, default_value = "")]
    pub end: String,
    #[arg(long, default_value = "")]
    pub duration: String,
    /// accurate = re-encode, fast = stream copy
    #[arg(long, default_value = "accurate")]
    pub mode: String,
    #[arg(long)]
    pub out: Option<PathBuf>,
}

impl From<Trim> for local_llm_media::trim::Options {
    fn from(a: Trim) -> Self {
        Self { input: a.input, start: a.start, end: a.end, duration: a.duration, mode: a.mode, out: a.out }
    }
}

#[derive(ClapArgs, Debug, Clone)]
pub struct Merge {
    #[arg(long = "input", required = true)]
    pub inputs: Vec<PathBuf>,
    /// Re-encode for mixed formats, resolutions or missing audio
    #[arg(long)]
    pub reencode: bool,
    /// Crossfade between the clips in seconds (implies re-encoding)
    #[arg(long, default_value_t = 0.0)]
    pub crossfade: f32,
    #[arg(long)]
    pub out: Option<PathBuf>,
}

impl From<Merge> for local_llm_media::merge::Options {
    fn from(a: Merge) -> Self {
        Self { inputs: a.inputs, reencode: a.reencode || a.crossfade > 0.0, crossfade: a.crossfade, out: a.out }
    }
}

#[derive(ClapArgs, Debug, Clone)]
pub struct Speed {
    #[arg(long)]
    pub input: PathBuf,
    #[arg(long, default_value_t = 1.0)]
    pub speed: f64,
    #[arg(long)]
    pub reverse: bool,
    #[arg(long)]
    pub boomerang: bool,
    #[arg(long)]
    pub mute: bool,
    #[arg(long)]
    pub out: Option<PathBuf>,
}

impl From<Speed> for local_llm_media::speed::Options {
    fn from(a: Speed) -> Self {
        Self { input: a.input, speed: a.speed, reverse: a.reverse, boomerang: a.boomerang, mute: a.mute, out: a.out }
    }
}

#[derive(ClapArgs, Debug, Clone)]
pub struct Transform {
    #[arg(long)]
    pub input: PathBuf,
    #[arg(long, default_value_t = 0)]
    pub width: u32,
    #[arg(long, default_value_t = 0)]
    pub height: u32,
    #[arg(long, default_value = "contain")]
    pub fit: String,
    #[arg(long, default_value = "0")]
    pub rotate: String,
    #[arg(long)]
    pub flip_h: bool,
    #[arg(long)]
    pub flip_v: bool,
    /// w:h:x:y
    #[arg(long, default_value = "")]
    pub crop: String,
    #[arg(long = "pad-color", default_value = "black")]
    pub pad_color: String,
    #[arg(long)]
    pub out: Option<PathBuf>,
}

impl From<Transform> for local_llm_media::transform::Options {
    fn from(a: Transform) -> Self {
        Self { input: a.input, width: a.width, height: a.height, fit: a.fit, rotate: a.rotate, flip_h: a.flip_h, flip_v: a.flip_v, crop: a.crop, pad_color: a.pad_color, out: a.out }
    }
}

#[derive(ClapArgs, Debug, Clone)]
pub struct Extract {
    #[arg(long)]
    pub input: PathBuf,
    /// fps, every or scene
    #[arg(long, default_value = "every")]
    pub mode: String,
    #[arg(long, default_value_t = 1.0)]
    pub fps: f64,
    #[arg(long, default_value_t = 2.0)]
    pub every: f64,
    #[arg(long = "scene-threshold", default_value_t = 0.3)]
    pub scene_threshold: f64,
    #[arg(long = "max-frames", default_value_t = 200)]
    pub max_frames: u32,
    #[arg(long = "contact-sheet")]
    pub contact_sheet: bool,
    #[arg(long, default_value_t = 4)]
    pub cols: u32,
    #[arg(long)]
    pub out: Option<PathBuf>,
}

impl From<Extract> for local_llm_media::extract::Options {
    fn from(a: Extract) -> Self {
        Self { input: a.input, mode: a.mode, fps: a.fps, every: a.every, scene_threshold: a.scene_threshold, max_frames: a.max_frames, contact_sheet: a.contact_sheet, cols: a.cols, out: a.out }
    }
}

#[derive(ClapArgs, Debug, Clone)]
pub struct Compare {
    #[arg(long)]
    pub a: PathBuf,
    #[arg(long)]
    pub b: PathBuf,
    /// hstack or vstack
    #[arg(long, default_value = "hstack")]
    pub mode: String,
    #[arg(long = "label-a", default_value = "A")]
    pub label_a: String,
    #[arg(long = "label-b", default_value = "B")]
    pub label_b: String,
    /// a, b or none
    #[arg(long, default_value = "a")]
    pub audio: String,
    #[arg(long)]
    pub out: Option<PathBuf>,
}

impl From<Compare> for local_llm_media::compare::Options {
    fn from(a: Compare) -> Self {
        Self { a: a.a, b: a.b, mode: a.mode, label_a: a.label_a, label_b: a.label_b, audio: a.audio, out: a.out }
    }
}

#[derive(ClapArgs, Debug, Clone)]
pub struct Slideshow {
    /// Image file or folder (repeatable)
    #[arg(long = "input", required = true)]
    pub inputs: Vec<PathBuf>,
    #[arg(long, default_value = "")]
    pub audio: String,
    #[arg(long, default_value_t = 3.0)]
    pub duration: f64,
    #[arg(long, default_value_t = 30)]
    pub fps: u32,
    #[arg(long, default_value_t = 1920)]
    pub width: u32,
    #[arg(long, default_value_t = 1080)]
    pub height: u32,
    /// contain or cover
    #[arg(long, default_value = "contain")]
    pub fit: String,
    #[arg(long)]
    pub out: Option<PathBuf>,
}

impl From<Slideshow> for local_llm_media::slideshow::Options {
    fn from(a: Slideshow) -> Self {
        Self { inputs: a.inputs, audio: a.audio, duration: a.duration, fps: a.fps, width: a.width, height: a.height, fit: a.fit, out: a.out }
    }
}

#[derive(ClapArgs, Debug, Clone)]
pub struct Overlay {
    #[arg(long)]
    pub input: PathBuf,
    #[arg(long, default_value = "")]
    pub text: String,
    #[arg(long = "text-x", default_value = "(w-text_w)/2")]
    pub text_x: String,
    #[arg(long = "text-y", default_value = "h-th-40")]
    pub text_y: String,
    #[arg(long = "font-size", default_value_t = 48)]
    pub font_size: u32,
    #[arg(long = "font-color", default_value = "white")]
    pub font_color: String,
    /// Draw a box behind the text
    #[arg(long = "box")]
    pub box_enabled: bool,
    #[arg(long = "box-color", default_value = "black@0.5")]
    pub box_color: String,
    /// Overlay image/logo
    #[arg(long, default_value = "")]
    pub image: String,
    #[arg(long = "image-x", default_value = "W-w-20")]
    pub image_x: String,
    #[arg(long = "image-y", default_value = "H-h-20")]
    pub image_y: String,
    #[arg(long = "image-scale", default_value_t = 1.0)]
    pub image_scale: f32,
    #[arg(long = "image-opacity", default_value_t = 1.0)]
    pub image_opacity: f32,
    /// Font file for the text (a common system font when empty)
    #[arg(long)]
    pub font: Option<PathBuf>,
    /// Output folder
    #[arg(long)]
    pub out: Option<PathBuf>,
}

impl From<Overlay> for local_llm_media::overlay::Options {
    fn from(a: Overlay) -> Self {
        Self {
            input: a.input,
            text: a.text,
            text_x: a.text_x,
            text_y: a.text_y,
            font_size: a.font_size,
            font_color: a.font_color,
            text_box: a.box_enabled,
            box_color: a.box_color,
            image: (!a.image.trim().is_empty()).then(|| PathBuf::from(a.image.trim())),
            image_x: a.image_x,
            image_y: a.image_y,
            image_scale: a.image_scale,
            image_opacity: a.image_opacity,
            font: a.font,
            out: a.out,
        }
    }
}

#[derive(ClapArgs, Debug, Clone)]
pub struct Adjust {
    #[arg(long)]
    pub input: PathBuf,
    /// -1..1
    #[arg(long, default_value_t = 0.0)]
    pub brightness: f32,
    /// 0..3
    #[arg(long, default_value_t = 1.0)]
    pub contrast: f32,
    /// 0..3
    #[arg(long, default_value_t = 1.0)]
    pub saturation: f32,
    /// 0.1..10
    #[arg(long, default_value_t = 1.0)]
    pub gamma: f32,
    #[arg(long)]
    pub vignette: bool,
    #[arg(long)]
    pub grayscale: bool,
    #[arg(long = "fade-in", default_value_t = 0.0)]
    pub fade_in: f32,
    #[arg(long = "fade-out", default_value_t = 0.0)]
    pub fade_out: f32,
    /// Needed for fade-out; probed from the input when 0
    #[arg(long, default_value_t = 0.0)]
    pub duration: f64,
    /// Output folder
    #[arg(long)]
    pub out: Option<PathBuf>,
}

impl From<Adjust> for local_llm_media::adjust::Options {
    fn from(a: Adjust) -> Self {
        Self { input: a.input, brightness: a.brightness, contrast: a.contrast, saturation: a.saturation, gamma: a.gamma, vignette: a.vignette, grayscale: a.grayscale, fade_in: a.fade_in, fade_out: a.fade_out, duration: a.duration, out: a.out }
    }
}

#[derive(ClapArgs, Debug, Clone)]
pub struct Social {
    #[arg(long)]
    pub input: PathBuf,
    /// Output preset: vertical, square, landscape or portrait (repeatable)
    #[arg(long = "preset")]
    pub presets: Vec<String>,
    /// crop to fill or pad to fit
    #[arg(long, default_value = "crop")]
    pub mode: String,
    /// Optional .srt/.ass to burn in
    #[arg(long, default_value = "")]
    pub captions: String,
    /// Optional title card text
    #[arg(long, default_value = "")]
    pub title: String,
    /// Optional brand_kit.json
    #[arg(long = "brand-kit", default_value = "")]
    pub brand_kit: String,
    /// Output folder
    #[arg(long)]
    pub out: Option<PathBuf>,
}

impl From<Social> for local_llm_media::social::Options {
    fn from(a: Social) -> Self {
        Self {
            input: a.input,
            presets: a.presets,
            mode: a.mode,
            captions: (!a.captions.trim().is_empty()).then(|| PathBuf::from(a.captions.trim())),
            title: a.title,
            brand_kit: (!a.brand_kit.trim().is_empty()).then(|| PathBuf::from(a.brand_kit.trim())),
            out: a.out,
        }
    }
}

#[derive(ClapArgs, Debug, Clone)]
pub struct AudioMix {
    /// Main voiceover/speech audio
    #[arg(long)]
    pub voice: PathBuf,
    /// Background music bed (looped, ducked under the voice)
    #[arg(long, default_value = "")]
    pub music: String,
    /// Extra SFX/audio layer (repeatable)
    #[arg(long = "sfx")]
    pub sfx: Vec<PathBuf>,
    #[arg(long, default_value = "")]
    pub out: String,
    /// mp3, wav or m4a
    #[arg(long, default_value = "mp3")]
    pub format: String,
    /// Music volume before ducking (0-1)
    #[arg(long = "music-volume", default_value_t = 0.20)]
    pub music_volume: f32,
    /// Ducking amount (sidechain ratio)
    #[arg(long, default_value_t = 8.0)]
    pub duck: f32,
    #[arg(long = "fade-in", default_value_t = 0.5)]
    pub fade_in: f32,
    #[arg(long = "fade-out", default_value_t = 1.0)]
    pub fade_out: f32,
    /// Apply EBU R128 loudness normalization to the final mix
    #[arg(long)]
    pub loudnorm: bool,
}

impl From<AudioMix> for local_llm_media::audio::Options {
    fn from(a: AudioMix) -> Self {
        Self {
            voice: a.voice,
            music: (!a.music.trim().is_empty()).then(|| PathBuf::from(a.music.trim())),
            sfx: a.sfx,
            out: (!a.out.trim().is_empty()).then(|| PathBuf::from(a.out.trim())),
            format: a.format,
            music_volume: a.music_volume,
            duck: a.duck,
            fade_in: a.fade_in,
            fade_out: a.fade_out,
            loudnorm: a.loudnorm,
        }
    }
}

#[derive(ClapArgs, Debug, Clone)]
pub struct Qa {
    #[arg(long = "input")]
    pub inputs: Vec<PathBuf>,
    /// Positional input files
    #[arg(value_name = "INPUT")]
    pub positional: Vec<PathBuf>,
    #[arg(long)]
    pub out: Option<PathBuf>,
    #[arg(long)]
    pub strict: bool,
}

impl From<Qa> for local_llm_media::qa::Options {
    fn from(mut a: Qa) -> Self {
        a.inputs.append(&mut a.positional);
        Self { inputs: a.inputs, out: a.out, strict: a.strict }
    }
}

#[derive(ClapArgs, Debug, Clone)]
pub struct Chapters {
    #[arg(long)]
    pub input: PathBuf,
    #[arg(long = "scene-threshold", default_value_t = 0.30)]
    pub scene_threshold: f64,
    #[arg(long = "silence-noise", default_value = "-30dB")]
    pub silence_noise: String,
    #[arg(long = "silence-min", default_value_t = 0.8)]
    pub silence_min: f64,
    #[arg(long = "min-chapter", default_value_t = 20.0)]
    pub min_chapter: f64,
    #[arg(long)]
    pub out: Option<PathBuf>,
}

impl From<Chapters> for local_llm_media::chapters::Options {
    fn from(a: Chapters) -> Self {
        Self { input: a.input, scene_threshold: a.scene_threshold, silence_noise: a.silence_noise, silence_min: a.silence_min, min_chapter: a.min_chapter, out: a.out }
    }
}

#[derive(ClapArgs, Debug, Clone)]
pub struct Gallery {
    #[arg(long = "scan-dir")]
    pub scan_dirs: Vec<PathBuf>,
    #[arg(long)]
    pub out: Option<PathBuf>,
    #[arg(long, default_value_t = 200)]
    pub limit: usize,
    #[arg(long, default_value = "local-llm gallery")]
    pub title: String,
}

impl From<Gallery> for local_llm_media::gallery::Options {
    fn from(a: Gallery) -> Self {
        Self { scan_dirs: a.scan_dirs, out: a.out, limit: a.limit, title: a.title }
    }
}

#[derive(ClapArgs, Debug, Clone)]
pub struct Assets {
    #[arg(long = "scan-dir")]
    pub scan_dirs: Vec<PathBuf>,
    #[arg(long)]
    pub out: Option<PathBuf>,
    #[arg(long = "ext")]
    pub exts: Vec<String>,
    #[arg(long, default_value_t = 0)]
    pub limit: usize,
    #[arg(long)]
    pub hash: bool,
    #[arg(long = "hash-limit-mb", default_value_t = 512)]
    pub hash_limit_mb: u64,
}

impl From<Assets> for local_llm_media::assets::Options {
    fn from(a: Assets) -> Self {
        Self { scan_dirs: a.scan_dirs, out: a.out, exts: a.exts, limit: a.limit, hash: a.hash, hash_limit_mb: a.hash_limit_mb }
    }
}

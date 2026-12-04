mod animate;
mod brandkit;
mod caricatures;
mod characters;
mod comedy;
mod img2video;
mod soundfx;
mod stickers;
mod top5;
mod vectorize;
mod videoprod;
mod mediaqa;
mod audiomix;
mod thumbnail;
mod storyboard;
mod assetlibrary;
mod podcast;
mod socialexport;
mod captions;
mod localize;
mod pipeline;
mod gallery;
mod chapters;
mod compare;
mod slideshow;
mod extract;
mod trim;
mod merge;
mod transform;
mod speed;
mod overlay;
mod adjust;
mod audioedit;
mod editor;
pub mod widgets;

use std::path::{Path, PathBuf};

use eframe::egui;
use serde::{Deserialize, Serialize};

use crate::models::ollama_id;
use crate::servers::Server;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
pub enum Provider {
    #[default]
    OpenRouter,
    Ollama,
    /// OpenCode Zen free models through opencode-wrap (no key, needs OpenCode 2)
    OpenCode,
    /// The llama.cpp router the GUI starts on the Coding page (`llama serve`, one GGUF)
    LlamaCpp,
    /// LocalAI/OpenAI-compatible local server (self-hosted, local mode)
    LocalAI,
}

impl Provider {
    pub fn from_env(value: &str, has_key: bool) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "ollama" => Provider::Ollama,
            "openrouter" => Provider::OpenRouter,
            "opencode" => Provider::OpenCode,
            "llamacpp" | "llama-cpp" | "llama.cpp" => Provider::LlamaCpp,
            "localai" | "local-ai" | "local_ai" => Provider::LocalAI,
            _ if has_key => Provider::OpenRouter,
            _ => Provider::Ollama,
        }
    }

    pub fn env_value(self) -> &'static str {
        match self {
            Provider::OpenRouter => "openrouter",
            Provider::Ollama => "ollama",
            Provider::OpenCode => "opencode",
            Provider::LlamaCpp => "llamacpp",
            Provider::LocalAI => "localai",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Provider::OpenRouter => "OpenRouter",
            Provider::Ollama => "Ollama",
            Provider::OpenCode => "OpenCode Zen",
            Provider::LlamaCpp => "llama.cpp",
            Provider::LocalAI => "Local AI",
        }
    }
}


/// How the flows reach the vision LLM (from `.env`).
pub struct Llm {
    pub provider: Provider,
    pub ollama_model: String,
}

/// What a run needs before it can start.
#[derive(Default)]
pub struct Needs {
    pub env: Vec<&'static str>,
    pub models: Vec<String>,
    pub servers: Vec<Server>,
}

impl Needs {
    fn llm(&mut self, llm: &Llm) {
        match llm.provider {
            Provider::OpenRouter => self.env.push("OPENROUTER_API_KEY"),
            Provider::OpenCode | Provider::LlamaCpp | Provider::LocalAI => {}
            Provider::Ollama => {
                self.models.push(ollama_id(&llm.ollama_model));
                self.servers.push(Server::Ollama);
            }
        }
    }

    fn comfy(&mut self, models: &[&str]) {
        self.servers.push(Server::Comfy);
        self.models.extend(models.iter().map(|m| m.to_string()));
    }
}

pub const FLUX1: &[&str] = &["flux1-schnell", "t5xxl-q5", "clip-l", "flux-ae"];
pub const WAN5B: &[&str] = &["wan22-5b", "umt5-xxl", "wan22-vae"];

pub fn model_preflight(needs: &Needs, models: &crate::models::Models) -> Vec<String> {
    let mut w = Vec::new();
    let mut missing = Vec::new();
    let mut vram: f32 = 0.0;
    let mut ram: f32 = 0.0;
    for id in &needs.models {
        if !models.status(id).usable() {
            missing.push(id.clone());
        }
        if let Some(m) = models.comfy_model(id) {
            vram = vram.max(m.vram_gb.unwrap_or(0.0));
            ram = ram.max(m.ram_gb.unwrap_or(0.0));
        } else if let Some(m) = models.local_model(id) {
            vram = vram.max(m.vram_gb.unwrap_or(0.0));
            ram = ram.max(m.ram_gb.unwrap_or(0.0));
        } else if let Some(name) = id.strip_prefix("ollama:")
            && let Some(m) = models.ollama.iter().find(|o| o.model == name) {
                vram = vram.max(m.vram_gb.unwrap_or(0.0));
                ram = ram.max(m.ram_gb.unwrap_or(0.0));
            }
    }
    if !missing.is_empty() {
        let bytes = models.missing_bytes(&missing.iter().map(|s| s.as_str().to_string()).collect::<Vec<_>>());
        let disk = if bytes > 0 { format!(" (~{} download)", crate::sys::human(bytes)) } else { String::new() };
        w.push(format!("Missing models: {}{}", missing.join(", "), disk));
        if let Some(dir) = models.target_root()
            && let Some(free) = crate::sys::free_space(&dir)
            && bytes > 0 && free < bytes.saturating_add(2 * 1024 * 1024 * 1024) {
                w.push(format!("Low disk space: {} free in models folder; downloads may need ~{}.", crate::sys::human(free), crate::sys::human(bytes)));
            }
    }
    if vram > 0.0 || ram > 0.0 {
        let mut parts = Vec::new();
        if vram > 0.0 { parts.push(format!("{vram:.1} GB VRAM")); }
        if ram > 0.0 { parts.push(format!("{ram:.1} GB RAM")); }
        w.push(format!("Estimated model memory: {} (actual use varies by settings).", parts.join(" / ")));
    }
    w
}

pub trait Flow {
    fn title(&self) -> &'static str;
    fn blurb(&self) -> &'static str;
    fn script(&self) -> &'static str;
    /// The `local-llm-tools` subcommand when this flow is implemented in Rust; the Python script
    /// stays as documentation/fallback but is not started.
    fn rust_tool(&self) -> Option<&'static str> {
        None
    }
    fn ui(&mut self, ui: &mut egui::Ui, root: &Path);
    /// Command-line arguments, or what is missing in the form.
    fn args(&self) -> Result<Vec<String>, String>;
    fn needs(&self, llm: &Llm) -> Needs;
    fn out_dir(&self, root: &Path) -> PathBuf;
    fn drop_files(&mut self, _files: Vec<PathBuf>) {}
    /// Run in a visible console window (interactive login) instead of the log panel.
    fn console(&self, _root: &Path) -> bool {
        false
    }
    /// Built-in one-click profiles (name, short description).
    fn profiles(&self) -> &'static [(&'static str, &'static str)] {
        &[]
    }
    /// Apply a built-in profile. Returns true when the form changed.
    fn apply_profile(&mut self, _name: &str) -> bool {
        false
    }
    /// Warnings before run (VRAM/RAM/disk/model estimates). Empty means no known issues.
    fn preflight(&self, _llm: &Llm, _models: &crate::models::Models) -> Vec<String> {
        Vec::new()
    }
    /// Prompts/text inputs worth keeping in prompt history.
    fn prompts_for_history(&self) -> Vec<String> {
        Vec::new()
    }
    /// Apply a prompt from history (if supported).
    fn apply_history_prompt(&mut self, _prompt: &str) -> bool {
        false
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum FlowId {
    Stickers,
    Animate,
    Caricatures,
    Objects,
    Img2Video,
    Top5,
    Characters,
    Vectorize,
    SoundFx,
    Comedy,
    BrandKit,
    VideoProd,
    MediaQa,
    AudioMix,
    Thumbnail,
    Storyboard,
    AssetLibrary,
    Podcast,
    SocialExport,
    Captions,
    Localize,
    Pipeline,
    Gallery,
    Chapters,
    Compare,
    Slideshow,
    Extract,
    Trim,
    Merge,
    Transform,
    Speed,
    Overlay,
    Adjust,
    AudioEdit,
    Editor,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Category { Create, Edit, Publish, Tools }

impl Category {
    pub fn label(self) -> &'static str { match self { Category::Create=>"Create", Category::Edit=>"Edit Video", Category::Publish=>"Publish", Category::Tools=>"Tools" } }
    pub const ALL: [Category; 4] = [Category::Create, Category::Edit, Category::Publish, Category::Tools];
}

impl FlowId {
    pub fn category(self) -> Category {
        match self {
            FlowId::Stickers|FlowId::Animate|FlowId::Caricatures|FlowId::Objects|FlowId::Img2Video|FlowId::Characters|FlowId::Top5|FlowId::Comedy|FlowId::SoundFx|FlowId::Vectorize => Category::Create,
            FlowId::Editor|FlowId::Trim|FlowId::Merge|FlowId::Transform|FlowId::Speed|FlowId::Overlay|FlowId::Adjust|FlowId::AudioEdit|FlowId::Compare|FlowId::Slideshow|FlowId::Extract => Category::Edit,
            FlowId::VideoProd|FlowId::Thumbnail|FlowId::Captions|FlowId::Localize|FlowId::SocialExport|FlowId::Chapters|FlowId::Podcast|FlowId::Gallery|FlowId::Storyboard => Category::Publish,
            FlowId::BrandKit|FlowId::AssetLibrary|FlowId::Pipeline|FlowId::MediaQa|FlowId::AudioMix => Category::Tools,
        }
    }
    pub fn featured(self) -> bool {
        matches!(self, FlowId::Editor|FlowId::Img2Video|FlowId::Stickers|FlowId::Animate|FlowId::Comedy|FlowId::VideoProd|FlowId::Captions|FlowId::Thumbnail|FlowId::SocialExport|FlowId::Podcast)
    }
    pub fn icon(self) -> crate::icons::Icon {
        use crate::icons::*;
        match self {
            FlowId::Stickers => STICKER_EMOJI,
            FlowId::Animate => ANIMATION_PLAY,
            FlowId::Caricatures => DRAMA_MASKS,
            FlowId::Objects => CUBE_OUTLINE,
            FlowId::Img2Video => MOVIE_OPEN_PLAY,
            FlowId::Top5 => TROPHY,
            FlowId::Characters => ACCOUNT_GROUP,
            FlowId::Vectorize => VECTOR_CURVE,
            FlowId::SoundFx => WAVEFORM,
            FlowId::Comedy => EMOTICON_LOL_OUTLINE,
            FlowId::BrandKit => PALETTE,
            FlowId::VideoProd => MOVIE_OPEN_PLAY,
            FlowId::MediaQa => FILE_SEARCH_OUTLINE,
            FlowId::AudioMix => PLAYLIST_PLAY,
            FlowId::Thumbnail => TEXT_BOX_EDIT,
            FlowId::Storyboard => FILE_DOCUMENT_EDIT,
            FlowId::AssetLibrary => FOLDER_SEARCH_OUTLINE,
            FlowId::Podcast => WAVEFORM,
            FlowId::SocialExport => SHARE_VARIANT,
            FlowId::Captions => BOOKMARK_OUTLINE,
            FlowId::Localize => TRANSLATE,
            FlowId::Pipeline => PLAYLIST_PLAY,
            FlowId::Gallery => FOLDER_OPEN,
            FlowId::Chapters => HISTORY,
            FlowId::Compare => COMPARE,
            FlowId::Slideshow => ANIMATION_PLAY,
            FlowId::Extract => VIEW_GRID,
            FlowId::Trim => CONTENT_CUT,
            FlowId::Merge => PLAYLIST_PLUS,
            FlowId::Transform => CROP_ROTATE,
            FlowId::Speed => SPEEDOMETER,
            FlowId::Overlay => FORMAT_TEXTBOX,
            FlowId::Adjust => TUNE,
            FlowId::AudioEdit => VOLUME_HIGH,
            FlowId::Editor => PLAYLIST_EDIT,
        }
    }

    pub const ALL: [FlowId; 35] = [
        FlowId::Stickers,
        FlowId::Animate,
        FlowId::Caricatures,
        FlowId::Objects,
        FlowId::Img2Video,
        FlowId::Top5,
        FlowId::Comedy,
        FlowId::Characters,
        FlowId::Vectorize,
        FlowId::SoundFx,
        FlowId::BrandKit,
        FlowId::VideoProd,
        FlowId::Editor,
        FlowId::MediaQa,
        FlowId::AudioMix,
        FlowId::Thumbnail,
        FlowId::Storyboard,
        FlowId::AssetLibrary,
        FlowId::Podcast,
        FlowId::SocialExport,
        FlowId::Captions,
        FlowId::Localize,
        FlowId::Pipeline,
        FlowId::Gallery,
        FlowId::Chapters,
        FlowId::Compare,
        FlowId::Slideshow,
        FlowId::Extract,
        FlowId::Trim,
        FlowId::Merge,
        FlowId::Transform,
        FlowId::Speed,
        FlowId::Overlay,
        FlowId::Adjust,
        FlowId::AudioEdit,
    ];
}

/// Every form's last state, saved with the GUI config.
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Forms {
    stickers: stickers::Stickers,
    animate: animate::Animate,
    caricatures: caricatures::Caricatures,
    objects: caricatures::Caricatures,
    img2video: img2video::Img2Video,
    top5: top5::Top5,
    characters: characters::Characters,
    vectorize: vectorize::Vectorize,
    soundfx: soundfx::SoundFx,
    comedy: comedy::Comedy,
    brandkit: brandkit::BrandKit,
    videoprod: videoprod::VideoProd,
    mediaqa: mediaqa::MediaQa,
    audiomix: audiomix::AudioMix,
    thumbnail: thumbnail::Thumbnail,
    storyboard: storyboard::Storyboard,
    assetlibrary: assetlibrary::AssetLibrary,
    podcast: podcast::Podcast,
    socialexport: socialexport::SocialExport,
    captions: captions::Captions,
    localize: localize::Localize,
    pipeline: pipeline::Pipeline,
    gallery: gallery::Gallery,
    chapters: chapters::Chapters,
    compare: compare::Compare,
    slideshow: slideshow::Slideshow,
    extract: extract::Extract,
    trim: trim::Trim,
    merge: merge::Merge,
    transform: transform::Transform,
    speed: speed::Speed,
    overlay: overlay::Overlay,
    adjust: adjust::Adjust,
    audioedit: audioedit::AudioEdit,
    pub editor: editor::Editor,
}

impl Default for Forms {
    fn default() -> Self {
        Self {
            stickers: Default::default(),
            animate: Default::default(),
            caricatures: caricatures::Caricatures::people(),
            objects: caricatures::Caricatures::things(),
            img2video: Default::default(),
            top5: Default::default(),
            characters: Default::default(),
            vectorize: Default::default(),
            soundfx: Default::default(),
            comedy: Default::default(),
            brandkit: Default::default(),
            videoprod: Default::default(),
            mediaqa: Default::default(),
            audiomix: Default::default(),
            thumbnail: Default::default(),
            storyboard: Default::default(),
            assetlibrary: Default::default(),
            podcast: Default::default(),
            socialexport: Default::default(),
            captions: Default::default(),
            localize: Default::default(),
            pipeline: Default::default(),
            gallery: Default::default(),
            chapters: Default::default(),
            compare: Default::default(),
            slideshow: Default::default(),
            extract: Default::default(),
            trim: Default::default(),
            merge: Default::default(),
            transform: Default::default(),
            speed: Default::default(),
            overlay: Default::default(),
            adjust: Default::default(),
            audioedit: Default::default(),
            editor: Default::default(),
        }
    }
}

impl Forms {
    pub fn get(&self, id: FlowId) -> &dyn Flow {
        match id {
            FlowId::Stickers => &self.stickers,
            FlowId::Animate => &self.animate,
            FlowId::Caricatures => &self.caricatures,
            FlowId::Objects => &self.objects,
            FlowId::Img2Video => &self.img2video,
            FlowId::Top5 => &self.top5,
            FlowId::Characters => &self.characters,
            FlowId::Vectorize => &self.vectorize,
            FlowId::SoundFx => &self.soundfx,
            FlowId::Comedy => &self.comedy,
            FlowId::BrandKit => &self.brandkit,
            FlowId::VideoProd => &self.videoprod,
            FlowId::MediaQa => &self.mediaqa,
            FlowId::AudioMix => &self.audiomix,
            FlowId::Thumbnail => &self.thumbnail,
            FlowId::Storyboard => &self.storyboard,
            FlowId::AssetLibrary => &self.assetlibrary,
            FlowId::Podcast => &self.podcast,
            FlowId::SocialExport => &self.socialexport,
            FlowId::Captions => &self.captions,
            FlowId::Localize => &self.localize,
            FlowId::Pipeline => &self.pipeline,
            FlowId::Gallery => &self.gallery,
            FlowId::Chapters => &self.chapters,
            FlowId::Compare => &self.compare,
            FlowId::Slideshow => &self.slideshow,
            FlowId::Extract => &self.extract,
            FlowId::Trim => &self.trim,
            FlowId::Merge => &self.merge,
            FlowId::Transform => &self.transform,
            FlowId::Speed => &self.speed,
            FlowId::Overlay => &self.overlay,
            FlowId::Adjust => &self.adjust,
            FlowId::AudioEdit => &self.audioedit,
            FlowId::Editor => &self.editor,
        }
    }

    /// The form exactly as filled in, for the run's metadata.json.
    pub fn settings(&self, id: FlowId) -> serde_json::Value {
        let v = match id {
            FlowId::Stickers => serde_json::to_value(&self.stickers),
            FlowId::Animate => serde_json::to_value(&self.animate),
            FlowId::Caricatures => serde_json::to_value(&self.caricatures),
            FlowId::Objects => serde_json::to_value(&self.objects),
            FlowId::Img2Video => serde_json::to_value(&self.img2video),
            FlowId::Top5 => serde_json::to_value(&self.top5),
            FlowId::Characters => serde_json::to_value(&self.characters),
            FlowId::Vectorize => serde_json::to_value(&self.vectorize),
            FlowId::SoundFx => serde_json::to_value(&self.soundfx),
            FlowId::Comedy => serde_json::to_value(&self.comedy),
            FlowId::BrandKit => serde_json::to_value(&self.brandkit),
            FlowId::VideoProd => serde_json::to_value(&self.videoprod),
            FlowId::MediaQa => serde_json::to_value(&self.mediaqa),
            FlowId::AudioMix => serde_json::to_value(&self.audiomix),
            FlowId::Thumbnail => serde_json::to_value(&self.thumbnail),
            FlowId::Storyboard => serde_json::to_value(&self.storyboard),
            FlowId::AssetLibrary => serde_json::to_value(&self.assetlibrary),
            FlowId::Podcast => serde_json::to_value(&self.podcast),
            FlowId::SocialExport => serde_json::to_value(&self.socialexport),
            FlowId::Captions => serde_json::to_value(&self.captions),
            FlowId::Localize => serde_json::to_value(&self.localize),
            FlowId::Pipeline => serde_json::to_value(&self.pipeline),
            FlowId::Gallery => serde_json::to_value(&self.gallery),
            FlowId::Chapters => serde_json::to_value(&self.chapters),
            FlowId::Compare => serde_json::to_value(&self.compare),
            FlowId::Slideshow => serde_json::to_value(&self.slideshow),
            FlowId::Extract => serde_json::to_value(&self.extract),
            FlowId::Trim => serde_json::to_value(&self.trim),
            FlowId::Merge => serde_json::to_value(&self.merge),
            FlowId::Transform => serde_json::to_value(&self.transform),
            FlowId::Speed => serde_json::to_value(&self.speed),
            FlowId::Overlay => serde_json::to_value(&self.overlay),
            FlowId::Adjust => serde_json::to_value(&self.adjust),
            FlowId::AudioEdit => serde_json::to_value(&self.audioedit),
            FlowId::Editor => serde_json::to_value(&self.editor),
        };
        v.unwrap_or_default()
    }

    /// Replaces the form with saved settings (a preset); fields it lacks keep their defaults.
    pub fn set_settings(&mut self, id: FlowId, v: serde_json::Value) -> Result<(), String> {
        fn load<T: serde::de::DeserializeOwned>(slot: &mut T, v: serde_json::Value) -> Result<(), String> {
            *slot = serde_json::from_value(v).map_err(|e| format!("the preset doesn't fit this form: {e}"))?;
            Ok(())
        }
        match id {
            FlowId::Stickers => load(&mut self.stickers, v),
            FlowId::Animate => load(&mut self.animate, v),
            FlowId::Caricatures => load(&mut self.caricatures, v),
            FlowId::Objects => load(&mut self.objects, v),
            FlowId::Img2Video => load(&mut self.img2video, v),
            FlowId::Top5 => load(&mut self.top5, v),
            FlowId::Characters => load(&mut self.characters, v),
            FlowId::Vectorize => load(&mut self.vectorize, v),
            FlowId::SoundFx => load(&mut self.soundfx, v),
            FlowId::Comedy => load(&mut self.comedy, v),
            FlowId::BrandKit => load(&mut self.brandkit, v),
            FlowId::VideoProd => load(&mut self.videoprod, v),
            FlowId::MediaQa => load(&mut self.mediaqa, v),
            FlowId::AudioMix => load(&mut self.audiomix, v),
            FlowId::Thumbnail => load(&mut self.thumbnail, v),
            FlowId::Storyboard => load(&mut self.storyboard, v),
            FlowId::AssetLibrary => load(&mut self.assetlibrary, v),
            FlowId::Podcast => load(&mut self.podcast, v),
            FlowId::SocialExport => load(&mut self.socialexport, v),
            FlowId::Captions => load(&mut self.captions, v),
            FlowId::Localize => load(&mut self.localize, v),
            FlowId::Pipeline => load(&mut self.pipeline, v),
            FlowId::Gallery => load(&mut self.gallery, v),
            FlowId::Chapters => load(&mut self.chapters, v),
            FlowId::Compare => load(&mut self.compare, v),
            FlowId::Slideshow => load(&mut self.slideshow, v),
            FlowId::Extract => load(&mut self.extract, v),
            FlowId::Trim => load(&mut self.trim, v),
            FlowId::Merge => load(&mut self.merge, v),
            FlowId::Transform => load(&mut self.transform, v),
            FlowId::Speed => load(&mut self.speed, v),
            FlowId::Overlay => load(&mut self.overlay, v),
            FlowId::Adjust => load(&mut self.adjust, v),
            FlowId::AudioEdit => load(&mut self.audioedit, v),
            FlowId::Editor => load(&mut self.editor, v),
        }
    }

    pub fn get_mut(&mut self, id: FlowId) -> &mut dyn Flow {
        match id {
            FlowId::Stickers => &mut self.stickers,
            FlowId::Animate => &mut self.animate,
            FlowId::Caricatures => &mut self.caricatures,
            FlowId::Objects => &mut self.objects,
            FlowId::Img2Video => &mut self.img2video,
            FlowId::Top5 => &mut self.top5,
            FlowId::Characters => &mut self.characters,
            FlowId::Vectorize => &mut self.vectorize,
            FlowId::SoundFx => &mut self.soundfx,
            FlowId::Comedy => &mut self.comedy,
            FlowId::BrandKit => &mut self.brandkit,
            FlowId::VideoProd => &mut self.videoprod,
            FlowId::MediaQa => &mut self.mediaqa,
            FlowId::AudioMix => &mut self.audiomix,
            FlowId::Thumbnail => &mut self.thumbnail,
            FlowId::Storyboard => &mut self.storyboard,
            FlowId::AssetLibrary => &mut self.assetlibrary,
            FlowId::Podcast => &mut self.podcast,
            FlowId::SocialExport => &mut self.socialexport,
            FlowId::Captions => &mut self.captions,
            FlowId::Localize => &mut self.localize,
            FlowId::Pipeline => &mut self.pipeline,
            FlowId::Gallery => &mut self.gallery,
            FlowId::Chapters => &mut self.chapters,
            FlowId::Compare => &mut self.compare,
            FlowId::Slideshow => &mut self.slideshow,
            FlowId::Extract => &mut self.extract,
            FlowId::Trim => &mut self.trim,
            FlowId::Merge => &mut self.merge,
            FlowId::Transform => &mut self.transform,
            FlowId::Speed => &mut self.speed,
            FlowId::Overlay => &mut self.overlay,
            FlowId::Adjust => &mut self.adjust,
            FlowId::AudioEdit => &mut self.audioedit,
            FlowId::Editor => &mut self.editor,
        }
    }
}

// ---------------------------------------------------------------- argument helpers
fn opt(a: &mut Vec<String>, flag: &str, value: &str) {
    if !value.trim().is_empty() {
        a.push(flag.into());
        a.push(value.trim().into());
    }
}

fn num<T: PartialEq + std::fmt::Display>(a: &mut Vec<String>, flag: &str, value: T, default: T) {
    if value != default {
        a.push(flag.into());
        a.push(value.to_string());
    }
}

fn flag(a: &mut Vec<String>, flag: &str, on: bool) {
    if on {
        a.push(flag.into());
    }
}

fn each(a: &mut Vec<String>, flag: &str, values: &[String]) {
    for v in values.iter().map(|v| v.trim()).filter(|v| !v.is_empty()) {
        a.push(flag.into());
        a.push(v.into());
    }
}

fn filled(values: &[String]) -> Vec<String> {
    values.iter().map(|v| v.trim().to_owned()).filter(|v| !v.is_empty()).collect()
}

fn required_file(path: &str, what: &str) -> Result<(), String> {
    if path.trim().is_empty() {
        Err(format!("choose {what}"))
    } else if !Path::new(path.trim()).exists() {
        Err(format!("{what} not found: {path}"))
    } else {
        Ok(())
    }
}

fn out_or(out: &str, default: PathBuf) -> PathBuf {
    if out.trim().is_empty() { default } else { PathBuf::from(out.trim()) }
}

const IMAGES: (&str, &[&str]) = ("Images", &["jpg", "jpeg", "png", "webp", "bmp"]);

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn presets_round_trip_every_form() {
        let mut forms = Forms::default();
        for id in FlowId::ALL {
            let saved = forms.settings(id);
            assert!(saved.is_object(), "{}", forms.get(id).title());
            forms.set_settings(id, saved.clone()).unwrap();
            assert_eq!(forms.settings(id), saved);
        }
        // an older preset missing fields keeps the defaults for them
        forms.set_settings(FlowId::Comedy, json!({ "topic": "x" })).unwrap();
        assert_eq!(forms.settings(FlowId::Comedy)["topic"], "x");
        let mut cfg = crate::config::Config::default();
        cfg.presets.entry(FlowId::Stickers).or_default().insert("cats".into(), forms.settings(FlowId::Stickers));
        let back: crate::config::Config = serde_json::from_str(&cfg.to_json()).unwrap();
        assert!(back.presets[&FlowId::Stickers].contains_key("cats"));
    }

    /// Checks the generated arguments against each script's real argparse (imports only, runs nothing).
    /// Needs the repo's embedded Python: `cargo test -- --ignored`
    #[test]
    #[ignore]
    fn args_match_the_scripts() {
        let root = crate::paths::find_repo(None).expect("run inside the local-llm checkout");
        let python = crate::paths::Paths { root: root.clone() }.python();
        let img = std::env::temp_dir().join("llm-gui-test.png");
        std::fs::write(&img, b"x").unwrap();
        let img = img.display().to_string();
        let cases: Vec<(Box<dyn Flow>, &str)> = vec![
            (Box::new(serde_json::from_value::<stickers::Stickers>(json!({"image": img})).unwrap()), "no text"),
            (Box::new(serde_json::from_value::<stickers::Stickers>(json!({"image": img, "text": "Own", "texts": ["Hi", "Yes"], "engine": "sdxl", "seed": 5, "out": "x"})).unwrap()), "own texts"),
            (Box::new(serde_json::from_value::<stickers::Stickers>(json!({"image": img, "text": "Llm", "lang": "German", "stylize": false, "count": 4})).unwrap()), "llm text"),
            (Box::new(serde_json::from_value::<animate::Animate>(json!({"inputs": [img], "mode": "ai", "prompt": "wave", "steps": 12, "seed": 3, "seconds": 2.5})).unwrap()), "ai"),
            (Box::new(serde_json::from_value::<animate::Animate>(json!({"inputs": [img], "motion": "hop"})).unwrap()), "motion"),
            (Box::new(serde_json::from_value::<caricatures::Caricatures>(json!({"names": ["Donald Trump", "Macron"]})).unwrap()), "who"),
            (Box::new(serde_json::from_value::<caricatures::Caricatures>(json!({"names": ["Trump"], "photo": img, "features": "tie", "builtin": [true, false, true, true, true, true], "custom": ["waving"], "vectorize": true, "seed": 1})).unwrap()), "photo"),
            (Box::new(serde_json::from_value::<caricatures::Caricatures>(json!({"things": true, "names": ["oil tanker"], "builtin": [true, true, false, false]})).unwrap()), "things"),
            (Box::new(serde_json::from_value::<img2video::Img2Video>(json!({"image": img, "prompts": ["waves"], "count": 2, "seconds": 4.0, "res": "4k", "steps": 12, "cfg": 4.5, "seed": 9})).unwrap()), "i2v"),
            (Box::new(serde_json::from_value::<top5::Top5>(json!({"topic": "cute", "subject": "cats", "channels": ["@a", "@b"], "since_midnight": false, "hours": 48.0, "format": "landscape", "headline": "Top", "title_bar": true, "audio": "original", "batch": 2, "intro": true, "subscribe": false, "clip_seconds": 20.0, "nvenc": true, "cached_only": true, "login": "code"})).unwrap()), "top5"),
            (Box::new(serde_json::from_value::<characters::Characters>(json!({"sources": ["https://youtube.com/@x", img], "max_videos": 3, "interval": 0.5, "matching": 0.8, "only_known": true, "vectorize": true, "names": img})).unwrap()), "chars"),
            (Box::new(serde_json::from_value::<vectorize::Vectorize>(json!({"image": img, "style": "logo", "mode": "bw", "out": "a.svg"})).unwrap()), "vec"),
            (Box::new(soundfx::SoundFx::default()), "sfx"),
            (Box::new(serde_json::from_value::<soundfx::SoundFx>(json!({"speech_mode": true, "speech": [img], "denoise": 0.5})).unwrap()), "speech"),
            (Box::new(serde_json::from_value::<comedy::Comedy>(json!({"topic": "Greenland", "cast": ["Trump"], "lang": "German", "seconds": 45, "preview": false, "format": "vertical", "draw_missing": false, "music": "none", "subtitles": false, "handle": "@x", "workers": 2, "seed": 4})).unwrap()), "comedy"),
            (Box::new(serde_json::from_value::<comedy::Comedy>(json!({"from_script": true, "script": img, "use_screenshots": true, "end_card": false, "voice_engine": "sapi"})).unwrap()), "comedy script"),
        ];
        let harness = r#"
import argparse, runpy, sys
orig = argparse.ArgumentParser.parse_args
def parse(self, args=None, namespace=None):
    orig(self, args, namespace)
    raise SystemExit(0)
argparse.ArgumentParser.parse_args = parse
script = sys.argv[1]
sys.argv = sys.argv[1:]
runpy.run_path(script, run_name="__main__")
"#;
        let mut failed = Vec::new();
        for (flow, name) in &cases {
            let args = flow.args().unwrap_or_else(|e| panic!("{name}: {e}"));
            let out = std::process::Command::new(&python)
                .args(["-s", "-c", harness])
                .arg(root.join(flow.script()))
                .args(&args)
                .current_dir(&root)
                .output()
                .unwrap();
            if !out.status.success() {
                failed.push(format!("{name} {args:?}: {}", String::from_utf8_lossy(&out.stderr).lines().last().unwrap_or("")));
            }
        }
        assert!(failed.is_empty(), "{failed:#?}");
    }
}

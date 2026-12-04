//! Shared foundation for the local-llm GUI and tools.
//!
//! Nothing in here may depend on egui or on a specific workflow: it only knows where a checkout
//! lives, where the one models folder is, and how to run an external program.

pub mod paths;
pub mod proc;
pub mod repo;
pub mod util;

pub use paths::{MODELS_KEY, OLLAMA, HUGGINGFACE, TORCH, U2NET};
pub use repo::Repo;

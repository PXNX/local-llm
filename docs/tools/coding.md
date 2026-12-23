# Coding / LLM

**GUI:** Coding / LLM (navigation) · **Code:** `src/gui/src/app/coding_page.rs`, `src/gui/src/coding.rs`, `src/gui/src/llamacpp.rs`

The page where local coding models are set up and the LLM provider used by every flow is chosen.

## Flow provider

`LLM_PROVIDER` in `.env` decides which backend the workflow scripts ask for text and images
(`common/llm.py`):

| Value | Backend | Key / endpoint |
|---|---|---|
| `openrouter` | OpenRouter cloud models | `OPENROUTER_API_KEY`, `OPENROUTER_MODEL`, `OPENROUTER_FALLBACKS` |
| `ollama` | local Ollama | `OLLAMA_MODEL` (default `qwen3-vl:4b`) |
| `opencode` | OpenCode Zen free models via opencode-wrap | `OPENCODE_MODEL`, `OPENCODE_WRAP_URL` |
| `llamacpp` | the llama.cpp router this page starts | `LLAMA_CPP_URL`, `LLAMA_CPP_MODEL` |
| `localai` | self-hosted OpenAI-compatible server | local mode |

`LLM_LOCAL_FALLBACK=1` lets flows fall back to the local Ollama model when every OpenRouter
model fails.

## Local coding profiles

`LLM_LOCAL_PROFILE` selects **Speed**, **Quality** or **200k** context. Each profile is an
Ollama variant built with `ollama create` from an already downloaded base model
(`LLM_CODING_SPEED_MODEL`, `LLM_CODING_QUALITY_MODEL`, `LLM_CODING_LONG_MODEL`), so nothing is
downloaded or copied - the weights are shared. Each variant fixes the context size and Qwen's
recommended sampling; the editor configs say whether the model thinks before answering.

## llama.cpp router

`src/gui/src/llamacpp.rs` starts `llama serve` hidden in the background with one GGUF and
exposes an OpenAI-compatible endpoint (default `http://127.0.0.1:8080`) for Pi, T3 Code and
OpenCode. The page can start/stop the router, load/unload models, and pick the context size
(16k up to 256k; default 65,536). Presets live in `config/llama-models.ini`; the default model is
`byteshape/Qwen3.6-35B-A3B-GGUF:Q4_K_S`, a MoE that fits the 6 GB GPU.

## Editors and benchmark

Buttons open the configured editors: **T3 Code**, **OpenCode** (terminal) and **Pi** (terminal).
The page also runs a small model benchmark; results are saved in the general settings file and
the resulting speed factor scales the queue's ETA estimates.

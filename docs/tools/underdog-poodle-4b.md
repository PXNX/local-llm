# Underdog Poodle 4B (vLLM)

Qwen3.5-4B fine-tune by Loyal AI / ConwayResearch, post-trained for agent work: tool calls, deciding when not to
call one, instruction following. Thinking is on by default. Text and image input, 262,144-token model window
(`config.json`), 131,072 used and measured in the card's τ³ runs.

- Model page: [loyal.ai/poodle](https://loyal.ai/poodle)
- Hugging Face: [LoyalAI/Underdog-Poodle-4B](https://huggingface.co/LoyalAI/Underdog-Poodle-4B) (the card's
  commands call it `ConwayResearch/Underdog-Poodle-4B`, same weights)
- 4B parameters, about 12.4 GB on disk (BF16 safetensors + an MLX copy), no GGUF in the repo.

## License

The checkpoint is **CC BY-NC 4.0**: non-commercial use with credit. Commercial use needs a separate license from
Conway (`license@conway.tech`). The base model Qwen3.5-4B is Apache-2.0 - that covers the base, not this fine-tune.

## What it needs here

vLLM 0.32.0 was what the authors tested (Python 3.12, NVIDIA H100). This machine (RTX 2060, 6 GB) has no vLLM,
no `pip` on PATH, no system Python, and WSL only has the Podman machine, which is not a Linux distro. vLLM does not
run natively on Windows, so the model cannot be served here as it is; the configs and the script are prepared so it
works once vLLM is available (a WSL2 distro, a Linux box, or a remote server).

A 6 GB card would not hold the 4B BF16 weights plus KV cache anyway - lower `--max-model-len`,
`--gpu-memory-utilization` and `--enforce-eager`, or let vLLM offload.

## Download

Into `MODELS_DIR` (`models\huggingface\`), never the user profile:

```powershell
$env:HF_HOME = "C:\dev\local-llm\models\huggingface"
$py = "C:\dev\local-llm\ComfyUI_windows_portable\python_embeded\python.exe"
& $py -c "from huggingface_hub import snapshot_download; snapshot_download('LoyalAI/Underdog-Poodle-4B', local_dir=r'C:\dev\local-llm\models\huggingface\Underdog-Poodle-4B', ignore_patterns=['mlx/*'])"
```

The ComfyUI Python has `huggingface_hub`; its `hf.exe` is not usable here (it exits 1 without output), so this
calls the API. The repo is public - set `$env:HF_TOKEN` if the hub rate-limits. `mlx/*` is skipped because only
vLLM needs the weights.

## Serve

```powershell
.\config\vllm\serve.ps1 -Model poodle
# or where vLLM is installed:
vllm serve C:\dev\local-llm\models\huggingface\Underdog-Poodle-4B `
  --served-model-name LoyalAI/Underdog-Poodle-4B `
  --tool-call-parser qwen3_coder --reasoning-parser qwen3 --enable-auto-tool-choice `
  --host 127.0.0.1 --port 8000 --max-model-len 131072
```

Keep thinking on and use temperature 0.6, top_p 0.95, top_k 20 (the card's settings; Qwen's own are 1.0 / 0.95 /
20 with a presence penalty of 1.5). The API is OpenAI-compatible at `http://127.0.0.1:8000/v1`.

## In OpenCode and Pi

Both configs already list it under the `vllm` provider, so it is selectable as soon as the server runs:

| | Entry |
|---|---|
| `config/opencode.json` | provider `vllm`, model `LoyalAI/Underdog-Poodle-4B`, context 131072, output 32768 |
| `config/pi-models.json` | provider `vllm`, id `LoyalAI/Underdog-Poodle-4B`, reasoning, 131072 / 32768 |

`config/opencode-local-tools.ts` treats `vllm` as local, so T3 Code's ~85 MCP tools do not flood its context; the
Pi extension already decides by hostname (`127.0.0.1`). The GUI's Coding page only manages the Ollama and
llama.cpp providers, so this one is not shown there.

## GGUF instead?

`mradermacher/Underdog-Poodle-4B-GGUF` and `-i1-GGUF` exist. llama.cpp is not installed on this machine
(`winget install ggml.llamacpp`) and Qwen3.5 support depends on the build, so nothing here is wired for it - the
vLLM path above is the one the model card supports.

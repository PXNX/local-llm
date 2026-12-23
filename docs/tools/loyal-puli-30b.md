# Loyal Puli 30B (ternary)

30B model by Loyal AI built on Meta's Muse Glimmer 1.5 30B with almost every weight stored as -1, 0 or +1. The
language model, tokenizer and chat template are 6.9 GB instead of 55.7 GB at 16 bits. 131,072-token context,
thinking with a strength setting, tool calls through the chat template, text only.

- Model page: [loyal.ai/puli](https://loyal.ai/puli)
- Hugging Face: [LoyalAI/Loyal-Puli-30B](https://huggingface.co/LoyalAI/Loyal-Puli-30B)

## License

**No Anthropic License v1.0 (NAL)**, see `LICENSE-NAL.txt` in the repo. Section 11 forbids Anthropic and its
subsidiaries from using it and forbids integrating it with Anthropic products in automated workflows (this
includes Claude and Claude Code). Section 10 asks for the attribution **Powered by Loyal Puli 30B by Loyal**
for the original release (and *Based on Loyal Puli 30B by Loyal*, plus a list of changes, for modified ones).
The base Muse Glimmer 1.5 30B stays Apache-2.0 with Meta's usage policy.

## What it needs here

There is no GGUF and no llama.cpp support - the ternary files use `glimmer-ternary-v2`, a format only this
repo's loaders read. The options in the card:

| Route | Needs | Fits here? |
|---|---|---|
| `puli_mlx.py` | Apple silicon, `mlx-lm` | no - Windows |
| `chat.py` packed | one CUDA GPU, PyTorch, safetensors, Triton, Transformers with Muse Glimmer 1.5 | no - 6.9 GB of packed weights plus KV cache is more than the 6 GB VRAM, and Triton is not installed |
| vLLM | unpack to 16-bit first: 56 GB extra disk and a GPU setup that fits 55.7 GB | no - ~57.6 GB free on C:, and a 6 GB card |

This machine has no vLLM and no WSL Linux distro, so nothing can serve it today. The config entries are prepared
for when a machine with a big GPU serves it.

## Download

```powershell
$env:HF_HOME = "C:\dev\local-llm\models\huggingface"
$py = "C:\dev\local-llm\ComfyUI_windows_portable\python_embeded\python.exe"
& $py -c "from huggingface_hub import snapshot_download; snapshot_download('LoyalAI/Loyal-Puli-30B', local_dir=r'C:\dev\local-llm\models\huggingface\Loyal-Puli-30B')"
```

6.9 GB (`hf.exe` in the ComfyUI Python's Scripts folder is not usable here, it exits 1 without output, so this
calls the API; the repo is public). Do not unpack it here - the 16-bit copy needs 56 GB more.

## Serve

Packed, on one CUDA GPU (from the model folder):

```powershell
& C:\dev\local-llm\ComfyUI_windows_portable\python_embeded\python.exe chat.py "Why does ice float?" --strength low --max-tokens 512
```

The embedded Python has torch 2.14 (CUDA), transformers 5.15.1 (it knows `muse_glimmer`) and safetensors, but no
Triton - and 6 GB of VRAM is too little for the packed weights anyway.

With vLLM, after unpacking the 16-bit copy on a machine that can hold it (`pip install torch safetensors`,
then from `models\huggingface\Loyal-Puli-30B`: `python unpack.py ..\Puli-bf16`, 56 GB):

```powershell
.\config\vllm\serve.ps1 -Model puli
# or:
vllm serve C:\dev\local-llm\models\huggingface\Puli-bf16 `
  --served-model-name LoyalAI/Loyal-Puli-30B `
  --language-model-only --max-model-len 131072 --host 127.0.0.1 --port 8000
```

Lower `--max-model-len` if the KV cache does not fit. Use temperature 1.0, top-p 0.95, top-k 64
(`generation_config.json`). Reasoning strength is `high` unless a request sends
`chat_template_kwargs: {"reasoning_strength": "low|medium|high|xhigh"}` - OpenCode and Pi cannot set that, so
they get the default.

## In OpenCode and Pi

| | Entry |
|---|---|
| `config/opencode.json` | provider `vllm`, model `LoyalAI/Loyal-Puli-30B`, context 131072, output 16384 |
| `config/pi-models.json` | provider `vllm`, id `LoyalAI/Loyal-Puli-30B`, reasoning, 131072 / 16384 |

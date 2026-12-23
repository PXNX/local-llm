# Serves Underdog Poodle 4B or Loyal Puli 30B with vLLM's OpenAI-compatible API on
# http://127.0.0.1:8000/v1, the "vllm" provider in config/opencode.json and config/pi-models.json.
#
# vLLM has no native Windows build, so this script only starts when `vllm` is on PATH (Linux, or a
# WSL2 distro). On a machine without it, it prints the exact command to run instead.
# Model folders live in MODELS_DIR (models\huggingface\...): see the docs for download steps:
#   docs/tools/underdog-poodle-4b.md, docs/tools/loyal-puli-30b.md
param(
    [ValidateSet("poodle", "puli")] [string]$Model = "poodle",
    [int]$Port = 8000,
    # 0 = the model's own default below
    [int]$MaxModelLen = 0
)
$ErrorActionPreference = "Stop"
$root = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$hf = Join-Path $root "models\huggingface"
$spec = @{
    poodle = @{
        served = "LoyalAI/Underdog-Poodle-4B"
        dir    = Join-Path $hf "Underdog-Poodle-4B"
        maxLen = 131072
        doc    = "docs/tools/underdog-poodle-4b.md"
        args   = @("--tool-call-parser", "qwen3_coder", "--reasoning-parser", "qwen3", "--enable-auto-tool-choice")
    }
    puli   = @{
        served = "LoyalAI/Loyal-Puli-30B"
        dir    = Join-Path $hf "Puli-bf16"
        maxLen = 131072
        doc    = "docs/tools/loyal-puli-30b.md"
        args   = @("--language-model-only")
    }
}[$Model]
if ($MaxModelLen -le 0) { $MaxModelLen = $spec.maxLen }
if (-not (Test-Path (Join-Path $spec.dir "config.json"))) {
    throw "No model at $($spec.dir). Download (and for Puli unpack) it first: $($spec.doc)"
}
$vllm = Get-Command vllm -ErrorAction SilentlyContinue
$line = "vllm serve `"$($spec.dir)`" --served-model-name $($spec.served) --host 127.0.0.1 --port $Port --max-model-len $MaxModelLen $($spec.args -join ' ')"
if (-not $vllm) {
    Write-Host "vLLM is not installed here, so $($spec.served) cannot start on this machine." -ForegroundColor Red
    Write-Host "vLLM has no native Windows build: run this on Linux or in a WSL2 distro with vLLM, or on another box, then:"
    Write-Host ""
    Write-Host "  $line"
    Write-Host ""
    Write-Host "OpenCode and Pi already have the 'vllm' provider for http://127.0.0.1:8000/v1."
    Write-Host "Full steps and the download commands: $($spec.doc)"
    exit 1
}
Write-Host "Starting $($spec.served) on http://127.0.0.1:$Port/v1 ..."
& $vllm.Source serve $spec.dir --served-model-name $spec.served --host 127.0.0.1 --port $Port --max-model-len $MaxModelLen @($spec.args)
exit $LASTEXITCODE

@echo off
rem Flow 22: Batch Pipeline Presets - run a JSON sequence of local-llm scripts.
setlocal
cd /d "%~dp0"
call "%~dp0common\models-env.bat"
set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"

if "%~1"=="" (
  echo Usage: 22-pipeline.bat --pipeline pipeline.json [--continue-on-error] [--out pipeline\out]
  pause & exit /b 1
)

"%PY%" -s "%~dp0pipeline\run_pipeline.py" %*
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


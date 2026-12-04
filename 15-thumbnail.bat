@echo off
rem Flow 15: Thumbnail / Poster generator with brand kit.
setlocal
cd /d "%~dp0"
if "%~1"=="" (
  echo Usage: 15-thumbnail.bat --title "My Video" [--subtitle "..."] [--background img.jpg] [--brand-kit brand_kit.json] [--preset youtube]
  pause & exit /b 1
)
set "TOOLS=%~dp0tools\target\release\local-llm-tools.exe"
if not exist "%TOOLS%" set "TOOLS=%~dp0tools\target\debug\local-llm-tools.exe"
if exist "%TOOLS%" (
  "%TOOLS%" run workflows/thumbnail/make_thumbnail.py -- %*
) else (
  call "%~dp0common\models-env.bat"
  set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"
  "%PY%" -s "%~dp0workflows\thumbnail\make_thumbnail.py" %*
)
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


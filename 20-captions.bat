@echo off
rem Flow 20: Auto-Subtitle / Caption - SRT/VTT/ASS generation and burn-in.
setlocal
cd /d "%~dp0"
if "%~1"=="" (
  echo Usage: 20-captions.bat --input video.mp4 [--captions subs.srt] [--transcribe] [--burn]
  pause & exit /b 1
)
set "TOOLS=%~dp0tools\target\release\local-llm-tools.exe"
if not exist "%TOOLS%" set "TOOLS=%~dp0tools\target\debug\local-llm-tools.exe"
if exist "%TOOLS%" (
  "%TOOLS%" run workflows/captions/make_captions.py -- %*
) else (
  call "%~dp0common\models-env.bat"
  set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"
  "%PY%" -s "%~dp0workflows\captions\make_captions.py" %*
)
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


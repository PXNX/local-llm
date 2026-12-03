@echo off
rem Flow 27: Frame Extractor - extract frames/contact sheet from video.
setlocal
cd /d "%~dp0"
call "%~dp0common\models-env.bat"
set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"

if "%~1"=="" (
  echo Usage: 27-extract-frames.bat --input video.mp4 [--mode every --every 2] [--contact-sheet]
  pause & exit /b 1
)

"%PY%" -s "%~dp0extract\extract_frames.py" %*
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


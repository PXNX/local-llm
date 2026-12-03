@echo off
rem Flow 24: Auto-Chapters / Highlights - scene/silence detection to chapter markers.
setlocal
cd /d "%~dp0"
call "%~dp0common\models-env.bat"
set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"

if "%~1"=="" (
  echo Usage: 24-chapters.bat --input video.mp4 [--min-chapter 20] [--scene-threshold 0.3]
  pause & exit /b 1
)

"%PY%" -s "%~dp0chapters\make_chapters.py" %*
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


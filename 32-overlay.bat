@echo off
rem Text/Overlay - ffmpeg video editing.
setlocal
cd /d "%~dp0"
call "%~dp0common\models-env.bat"
set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"

if "%~1"=="" (
  echo Usage: 32-overlay.bat --input video.mp4 --text "Hello" [--image logo.png]
  pause & exit /b 1
)

"%PY%" -s "%~dp0overlay\overlay_video.py" %*
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


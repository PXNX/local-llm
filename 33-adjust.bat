@echo off
rem Color/Filters - ffmpeg video editing.
setlocal
cd /d "%~dp0"
call "%~dp0common\models-env.bat"
set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"

if "%~1"=="" (
  echo Usage: 33-adjust.bat --input video.mp4 --brightness 0.1 --fade-in 1
  pause & exit /b 1
)

"%PY%" -s "%~dp0adjust\adjust_video.py" %*
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


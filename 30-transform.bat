@echo off
rem Transform - ffmpeg video editing.
setlocal
cd /d "%~dp0"
call "%~dp0common\models-env.bat"
set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"

if "%~1"=="" (
  echo Usage: 30-transform.bat --input video.mp4 --width 1280 --height 720 --rotate 90
  pause & exit /b 1
)

"%PY%" -s "%~dp0transform\transform_video.py" %*
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


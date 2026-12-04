@echo off
rem Trim/Cut - ffmpeg video editing.
setlocal
cd /d "%~dp0"
call "%~dp0common\models-env.bat"
set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"

if "%~1"=="" (
  echo Usage: 28-trim.bat --input video.mp4 --start 00:00:10 --end 00:00:30
  pause & exit /b 1
)

"%PY%" -s "%~dp0trim\trim_video.py" %*
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


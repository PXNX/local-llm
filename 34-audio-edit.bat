@echo off
rem Audio Edit - ffmpeg video editing.
setlocal
cd /d "%~dp0"
call "%~dp0common\models-env.bat"
set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"

if "%~1"=="" (
  echo Usage: 34-audio-edit.bat --input video.mp4 --mode replace --audio music.mp3
  pause & exit /b 1
)

"%PY%" -s "%~dp0audioedit\audio_edit.py" %*
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


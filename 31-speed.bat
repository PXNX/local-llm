@echo off
rem Speed/Reverse - ffmpeg video editing.
setlocal
cd /d "%~dp0"
if "%~1"=="" (
  echo Usage: 31-speed.bat --input video.mp4 --speed 1.5 [--reverse] [--boomerang]
  pause & exit /b 1
)
set "TOOLS=%~dp0tools\target\release\local-llm-tools.exe"
if not exist "%TOOLS%" set "TOOLS=%~dp0tools\target\debug\local-llm-tools.exe"
if exist "%TOOLS%" (
  "%TOOLS%" run workflows/speed/speed_video.py -- %*
) else (
  call "%~dp0common\models-env.bat"
  set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"
  "%PY%" -s "%~dp0workflows\speed\speed_video.py" %*
)
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


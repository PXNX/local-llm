@echo off
rem Video Editor - all-in-one trim/transform/color/overlay/audio render.
setlocal
cd /d "%~dp0"
if "%~1"=="" (
  echo Usage: 35-video-editor.bat --input video.mp4 [--start 5 --duration 10 --speed 1.2 --text "Hello"]
  pause & exit /b 1
)
set "TOOLS=%~dp0tools\target\release\local-llm-tools.exe"
if not exist "%TOOLS%" set "TOOLS=%~dp0tools\target\debug\local-llm-tools.exe"
if exist "%TOOLS%" (
  "%TOOLS%" run workflows/editor/edit_video.py -- %*
) else (
  call "%~dp0common\models-env.bat"
  set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"
  "%PY%" -s "%~dp0workflows\editor\edit_video.py" %*
)
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


@echo off
rem Flow 24: Auto-Chapters / Highlights - scene/silence detection to chapter markers.
setlocal
cd /d "%~dp0"
if "%~1"=="" (
  echo Usage: 24-chapters.bat --input video.mp4 [--min-chapter 20] [--scene-threshold 0.3]
  pause & exit /b 1
)
set "TOOLS=%~dp0tools\target\release\local-llm-tools.exe"
if not exist "%TOOLS%" set "TOOLS=%~dp0tools\target\debug\local-llm-tools.exe"
if exist "%TOOLS%" (
  "%TOOLS%" run workflows/chapters/make_chapters.py -- %*
) else (
  call "%~dp0common\models-env.bat"
  set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"
  "%PY%" -s "%~dp0workflows\chapters\make_chapters.py" %*
)
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


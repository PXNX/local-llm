@echo off
rem Flow 13: Media QA / delivery checks (ffprobe/ffmpeg).
setlocal
cd /d "%~dp0"
if "%~1"=="" (
  echo Usage: 13-media-qa.bat file1.mp4 [file2.mp3 ...] [--strict] [--out qa\out]
  pause & exit /b 1
)
set "TOOLS=%~dp0tools\target\release\local-llm-tools.exe"
if not exist "%TOOLS%" set "TOOLS=%~dp0tools\target\debug\local-llm-tools.exe"
if exist "%TOOLS%" (
  "%TOOLS%" run workflows/qa/check_media.py -- %*
) else (
  call "%~dp0common\models-env.bat"
  set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"
  "%PY%" -s "%~dp0workflows\qa\check_media.py" %*
)
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


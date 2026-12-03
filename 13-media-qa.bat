@echo off
rem Flow 13: Media QA / delivery checks (ffprobe/ffmpeg).
rem   Drag & drop media files onto this file, or pass them as arguments.
rem   Extra options: --strict  --out qa\out
setlocal
cd /d "%~dp0"
call "%~dp0common\models-env.bat"
set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"

if "%~1"=="" (
  echo Usage: 13-media-qa.bat file1.mp4 [file2.mp3 ...] [--strict] [--out qa\out]
  pause & exit /b 1
)

"%PY%" -s "%~dp0qa\check_media.py" %*
if errorlevel 1 ( echo. & echo QA found issues, see report above. & pause & exit /b 1 )
echo.
echo QA reports written to qa\out (or --out folder).
pause
exit /b 0


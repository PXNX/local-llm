@echo off
rem Flow 18: Podcast / Voiceover Studio - script to narrated audio with chapters/SRT.
setlocal
cd /d "%~dp0"
call "%~dp0common\models-env.bat"
set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"

if "%~1"=="" (
  echo Usage: 18-podcast.bat --input script.md [--title "My Podcast"] [--music bed.mp3] [--voice-engine auto]
  pause & exit /b 1
)

"%PY%" -s "%~dp0podcast\make_podcast.py" %*
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


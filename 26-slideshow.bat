@echo off
rem Flow 26: Slideshow Maker - images to video slideshow with optional music.
setlocal
cd /d "%~dp0"
if "%~1"=="" (
  echo Usage: 26-slideshow.bat --input images_folder [--input img2.jpg] [--audio music.mp3] [--duration 3]
  pause & exit /b 1
)
set "TOOLS=%~dp0tools\target\release\local-llm-tools.exe"
if not exist "%TOOLS%" set "TOOLS=%~dp0tools\target\debug\local-llm-tools.exe"
if exist "%TOOLS%" (
  "%TOOLS%" run workflows/slideshow/make_slideshow.py -- %*
) else (
  call "%~dp0common\models-env.bat"
  set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"
  "%PY%" -s "%~dp0workflows\slideshow\make_slideshow.py" %*
)
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


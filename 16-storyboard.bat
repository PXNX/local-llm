@echo off
rem Flow 16: Storyboard / Shotlist generator.
setlocal
cd /d "%~dp0"
if "%~1"=="" (
  echo Usage: 16-storyboard.bat --input script.txt [--title "..."] [--out storyboard\out]
  pause & exit /b 1
)
set "TOOLS=%~dp0tools\target\release\local-llm-tools.exe"
if not exist "%TOOLS%" set "TOOLS=%~dp0tools\target\debug\local-llm-tools.exe"
if exist "%TOOLS%" (
  "%TOOLS%" run workflows/storyboard/make_storyboard.py -- %*
) else (
  call "%~dp0common\models-env.bat"
  set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"
  "%PY%" -s "%~dp0workflows\storyboard\make_storyboard.py" %*
)
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


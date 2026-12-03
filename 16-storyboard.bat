@echo off
rem Flow 16: Storyboard / Shotlist generator.
setlocal
cd /d "%~dp0"
call "%~dp0common\models-env.bat"
set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"

if "%~1"=="" (
  echo Usage: 16-storyboard.bat --input script.txt [--title "..."] [--out storyboard\out]
  pause & exit /b 1
)

"%PY%" -s "%~dp0storyboard\make_storyboard.py" %*
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


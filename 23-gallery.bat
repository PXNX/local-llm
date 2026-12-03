@echo off
rem Flow 23: Gallery Export - browsable HTML gallery with thumbnails.
setlocal
cd /d "%~dp0"
call "%~dp0common\models-env.bat"
set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"

if "%~1"=="" (
  echo Usage: 23-gallery.bat --scan-dir outputs [--title "My Gallery"] [--out gallery\out]
  pause & exit /b 1
)

"%PY%" -s "%~dp0gallery\make_gallery.py" %*
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


@echo off
rem Flow 19: Social Export Pack - one video to vertical/square/landscape presets.
setlocal
cd /d "%~dp0"
call "%~dp0common\models-env.bat"
set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"

if "%~1"=="" (
  echo Usage: 19-social-export.bat --input video.mp4 [--preset vertical] [--preset square] [--mode crop|pad]
  pause & exit /b 1
)

"%PY%" -s "%~dp0social\export_social.py" %*
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


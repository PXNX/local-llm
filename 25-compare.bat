@echo off
rem Flow 25: Video Compare - side-by-side or stacked comparison.
setlocal
cd /d "%~dp0"
call "%~dp0common\models-env.bat"
set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"

if "%~1"=="" (
  echo Usage: 25-compare.bat --a a.mp4 --b b.mp4 [--mode hstack|vstack] [--audio a|b|none]
  pause & exit /b 1
)

"%PY%" -s "%~dp0compare\make_compare.py" %*
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


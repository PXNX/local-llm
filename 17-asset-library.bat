@echo off
rem Flow 17: Asset Library / Tagger - scan outputs, metadata/tags, duplicates, manifest.
setlocal
cd /d "%~dp0"
call "%~dp0common\models-env.bat"
set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"

if "%~1"=="" (
  echo Usage: 17-asset-library.bat [--scan-dir folder] [--hash] [--out assets\out]
  echo Scans repo root by default if no --scan-dir given.
)

"%PY%" -s "%~dp0assets\scan_assets.py" %*
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


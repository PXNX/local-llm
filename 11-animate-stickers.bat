@echo off
rem Flow 11: finished stickers (Flow 2) -> animated Telegram video stickers (WebM VP9 with transparency,
setlocal
cd /d "%~dp0"
if "%~1"=="" (
  echo Usage: 11-animate-stickers.bat <args>
  pause & exit /b 1
)
set "TOOLS=%~dp0tools\target\release\local-llm-tools.exe"
if not exist "%TOOLS%" set "TOOLS=%~dp0tools\target\debug\local-llm-tools.exe"
if exist "%TOOLS%" (
  "%TOOLS%" run workflows/stickers/animate_stickers.py -- %*
) else (
  call "%~dp0common\models-env.bat"
  set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"
  "%PY%" -s "%~dp0workflows\stickers\animate_stickers.py" %*
)
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


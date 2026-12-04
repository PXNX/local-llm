@echo off
rem Flow 4: trace a PNG/JPG into an SVG vector (like vectorizer.ai / Vector Magic), fully local (vtracer).
setlocal
cd /d "%~dp0"
if "%~1"=="" (
  echo Usage: 4-vectorize.bat <args>
  pause & exit /b 1
)
set "TOOLS=%~dp0tools\target\release\local-llm-tools.exe"
if not exist "%TOOLS%" set "TOOLS=%~dp0tools\target\debug\local-llm-tools.exe"
if exist "%TOOLS%" (
  "%TOOLS%" run workflows/vectorize/trace_svg.py -- %*
) else (
  call "%~dp0common\models-env.bat"
  set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"
  "%PY%" -s "%~dp0workflows\vectorize\trace_svg.py" %*
)
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


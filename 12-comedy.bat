@echo off
rem Flow 12: political comedy cartoon sketch (freeonis style) in 1080p 60 fps.
setlocal
cd /d "%~dp0"
if "%~1"=="" (
  echo Usage: 12-comedy.bat <args>
  pause & exit /b 1
)
set "TOOLS=%~dp0tools\target\release\local-llm-tools.exe"
if not exist "%TOOLS%" set "TOOLS=%~dp0tools\target\debug\local-llm-tools.exe"
if exist "%TOOLS%" (
  "%TOOLS%" run workflows/comedy/make_comedy.py -- %*
) else (
  call "%~dp0common\models-env.bat"
  set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"
  "%PY%" -s "%~dp0workflows\comedy\make_comedy.py" %*
)
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


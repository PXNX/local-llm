@echo off
rem Flow 21: Localization Pack - translate SRT subtitles into target languages via LLM.
setlocal
cd /d "%~dp0"
if "%~1"=="" (
  echo Usage: 21-localize.bat --input subs.srt --lang German --lang Spanish [--source-lang auto]
  pause & exit /b 1
)
set "TOOLS=%~dp0tools\target\release\local-llm-tools.exe"
if not exist "%TOOLS%" set "TOOLS=%~dp0tools\target\debug\local-llm-tools.exe"
if exist "%TOOLS%" (
  "%TOOLS%" run workflows/localize/localize_pack.py -- %*
) else (
  call "%~dp0common\models-env.bat"
  set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"
  "%PY%" -s "%~dp0workflows\localize\localize_pack.py" %*
)
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


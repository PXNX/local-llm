@echo off
rem Flow 21: Localization Pack - translate SRT subtitles into target languages via LLM.
setlocal
cd /d "%~dp0"
call "%~dp0common\models-env.bat"
set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"

if "%~1"=="" (
  echo Usage: 21-localize.bat --input subs.srt --lang German --lang Spanish [--source-lang auto]
  pause & exit /b 1
)

"%PY%" -s "%~dp0localize\localize_pack.py" %*
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


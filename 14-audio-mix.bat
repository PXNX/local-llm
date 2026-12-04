@echo off
rem Flow 14: Audio Mix / Ducking - voiceover + music bed + SFX, ffmpeg sidechain ducking.
setlocal
cd /d "%~dp0"
if "%~1"=="" (
  echo Usage: 14-audio-mix.bat --voice voice.wav --music music.mp3 [--sfx hit.wav] [--loudnorm] [--out out.mp3]
  pause & exit /b 1
)
set "TOOLS=%~dp0tools\target\release\local-llm-tools.exe"
if not exist "%TOOLS%" set "TOOLS=%~dp0tools\target\debug\local-llm-tools.exe"
if exist "%TOOLS%" (
  "%TOOLS%" run workflows/audio/mix_audio.py -- %*
) else (
  call "%~dp0common\models-env.bat"
  set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"
  "%PY%" -s "%~dp0workflows\audio\mix_audio.py" %*
)
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


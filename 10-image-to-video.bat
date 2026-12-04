@echo off
rem Flow 10: image -> short animated MP4 clip (Wan 2.2 TI2V 5B in ComfyUI, the image is the first frame).
setlocal
cd /d "%~dp0"
if "%~1"=="" (
  echo Usage: 10-image-to-video.bat <args>
  pause & exit /b 1
)
set "TOOLS=%~dp0tools\target\release\local-llm-tools.exe"
if not exist "%TOOLS%" set "TOOLS=%~dp0tools\target\debug\local-llm-tools.exe"
if exist "%TOOLS%" (
  "%TOOLS%" run workflows/img2video/make_video.py -- %*
) else (
  call "%~dp0common\models-env.bat"
  set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"
  "%PY%" -s "%~dp0workflows\img2video\make_video.py" %*
)
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


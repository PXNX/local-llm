@echo off
rem Merge/Concat - ffmpeg video editing.
setlocal
cd /d "%~dp0"
call "%~dp0common\models-env.bat"
set "PY=%~dp0ComfyUI_windows_portable\python_embeded\python.exe"

if "%~1"=="" (
  echo Usage: 29-merge.bat --input part1.mp4 --input part2.mp4 [--reencode]
  pause & exit /b 1
)

"%PY%" -s "%~dp0merge\merge_videos.py" %*
if errorlevel 1 ( echo. & echo Something went wrong. & pause & exit /b 1 )
pause
exit /b 0


@echo off
rem Start ComfyUI with repo MODELS_DIR env. GUI passes: start-comfyui.bat gui
cd /d "%~dp0"
set "TOOLS=%~dp0tools\target\release\local-llm-tools.exe"
if not exist "%TOOLS%" set "TOOLS=%~dp0tools\target\debug\local-llm-tools.exe"
if exist "%TOOLS%" (
  "%TOOLS%" start-comfyui
  if /i not "%~1"=="gui" pause
  exit /b %errorlevel%
)
call "%~dp0common\models-env.bat"
cd /d "%~dp0ComfyUI_windows_portable"
.\python_embeded\python.exe -s ComfyUI\main.py --windows-standalone-build --lowvram --models-directory "%MODELS_DIR%" --extra-model-paths-config "%~dp0config\comfyui-old-models.yaml"
if /i not "%~1"=="gui" pause


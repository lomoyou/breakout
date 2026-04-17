@echo off
cd /d "%~dp0"
echo Building...
cargo build --release 2>&1
if %ERRORLEVEL% NEQ 0 (
    echo Build failed!
    pause
    exit /b 1
)
echo Copying assets...
xcopy /Y /E /I "assets" "target\release\assets" >nul 2>&1
echo Launching...
start "" "target\release\breakout.exe"

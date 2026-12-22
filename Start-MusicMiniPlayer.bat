@echo off
setlocal
cd /d "%~dp0"
if not exist "dist\MusicMiniPlayer.exe" (
    echo MusicMiniPlayer.exe was not found in dist.
    pause
    exit /b 1
)
if not exist "dist\YandexMusicFirefox.zip" (
    echo YandexMusicFirefox.zip was not found in dist.
    pause
    exit /b 1
)
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "dist\Register-YandexFirefox.ps1"
if errorlevel 1 (
    echo Failed to register the Firefox local host.
    pause
    exit /b 1
)
echo Firefox local host is registered.
echo Load dist\YandexMusicFirefox.zip from about:debugging#/runtime/this-firefox.
echo This temporary add-on must be loaded again after Firefox restarts.
start "" "dist\MusicMiniPlayer.exe"

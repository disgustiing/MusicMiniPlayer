@echo off
setlocal
cd /d "%~dp0"
if not exist "dist\MusicMiniPlayer.exe" (
    echo MusicMiniPlayer.exe was not found in dist.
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
echo Install the signed MusicMiniPlayer add-on from Mozilla Add-ons in Firefox.
echo Open music.yandex.ru and start a track.
start "" "dist\MusicMiniPlayer.exe"

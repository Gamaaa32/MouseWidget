@echo off
rem Double-click to build the latest MouseGlass and run its installer (no PowerShell needed).
title MouseGlass update
cd /d "%~dp0src-tauri"

echo Membangun MouseGlass versi terbaru... (bisa beberapa menit)
echo.
call cargo tauri build
if errorlevel 1 (
  echo.
  echo Build gagal. Screenshot jendela ini dan kirim ke Claude.
  pause
  exit /b 1
)

set "SETUP="
for /f "delims=" %%f in ('dir /b /o-d "target\release\bundle\nsis\*-setup.exe" 2^>nul') do (
  if not defined SETUP set "SETUP=%%f"
)
if not defined SETUP (
  echo Installer tidak ditemukan di target\release\bundle\nsis.
  pause
  exit /b 1
)

echo.
echo Membuka installer: %SETUP%
start "" "target\release\bundle\nsis\%SETUP%"

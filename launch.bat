@echo off
title AURA Integrated System Launcher

echo ======================================================
echo 🚀 CLEARING OLD CHANNELS...
echo ======================================================
:: Kill any zombie processes using port 9001
powershell -Command "Get-NetTCPConnection -LocalPort 9001 -ErrorAction SilentlyContinue | ForEach-Object { Stop-Process -Id $_.OwningProcess -Force }"

echo ======================================================
echo 🚀 STARTING INTEGRATED RUST ENGINE (Port 9001)...
echo ======================================================
set PORT=9001
start "AURA Integrated Engine" cmd /k "cargo run"

:: Wait 3 seconds for compilation/execution of the server
timeout /t 3 /nobreak > nul

echo ======================================================
echo 🚀 OPENING FLIGHT DECK FRONTEND...
echo ======================================================
start "" "index.html"

echo ======================================================
echo 🟢 ALL SYSTEMS READY! Click "Launch Simulation" on the web page!
echo ======================================================

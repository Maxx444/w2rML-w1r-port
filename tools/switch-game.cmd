@echo off
rem Double-click this to switch Battle.net between the installed game and the test copy.
rem It says which one is in use now and asks before it changes anything.
rem What it does is in battlenet-switch.ps1, beside this file.
title Switch Warcraft II between the installed game and the test copy
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0battlenet-switch.ps1" -FromCmd
if %errorlevel%==3 exit /b 0
echo.
pause

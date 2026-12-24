@echo off
powershell.exe -NoProfile -NonInteractive -File "%~dp0control.ps1" "%~n0" %*
exit /b %errorlevel%

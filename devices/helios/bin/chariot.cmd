@echo off
node.exe "%~dp0..\chariot\run.cjs" %*
exit /b %errorlevel%

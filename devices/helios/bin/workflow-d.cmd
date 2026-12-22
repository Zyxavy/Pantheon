@echo off
node.exe "%~dp0..\workflow-d\run.cjs" %*
exit /b %errorlevel%

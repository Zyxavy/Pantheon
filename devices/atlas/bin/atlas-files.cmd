@echo off
python "%~dp0..\tools\es\atlas-files.py" %*
exit /b %errorlevel%

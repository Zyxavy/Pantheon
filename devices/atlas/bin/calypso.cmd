@echo off
python "%~dp0..\tools\rag\calypso.py" %*
exit /b %errorlevel%

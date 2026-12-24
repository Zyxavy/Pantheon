@echo off
"%~dp0..\tools\ocr\env\Scripts\python.exe" "%~dp0..\tools\ocr\aegle.py" %*
exit /b %errorlevel%

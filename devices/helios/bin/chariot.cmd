@echo off
if exist "%~dp0..\chariot\chariot-fast.exe" (
  if /i "%~1"=="status" goto :fast
  if /i "%~1"=="find" goto :fast
  if /i "%~1"=="--help" goto :fast
  if "%~1"=="" goto :fast
  if /i "%~1"=="logcat" (
    for %%A in (%*) do if /i "%%~A"=="--no-ai" goto :fast
  )
)
node.exe "%~dp0..\chariot\run.cjs" %*
exit /b %errorlevel%
:fast
"%~dp0..\chariot\chariot-fast.exe" %*
exit /b %errorlevel%

@echo off
REM Downloads latest stable chromedriver (Windows x64) for local testing

setlocal enabledelayedexpansion

set VERSION_URL=https://googlechromelabs.github.io/chrome-for-testing/LATEST_RELEASE_STABLE
for /f "delims=" %%v in ('powershell -Command "(Invoke-WebRequest -UseBasicParsing %VERSION_URL%).Content"') do set CHROME_DRIVER_VERSION=%%v
set DRIVER_URL=https://storage.googleapis.com/chrome-for-testing-public/%CHROME_DRIVER_VERSION%/win64/chromedriver-win64.zip

powershell -Command "Invoke-WebRequest -Uri %DRIVER_URL% -OutFile chromedriver.zip"
powershell -Command "Expand-Archive -Path chromedriver.zip -DestinationPath . -Force"
move /y chromedriver-win64\chromedriver.exe chromedriver.exe >nul
rmdir /s /q chromedriver-win64
del chromedriver.zip

echo chromedriver.exe downloaded.

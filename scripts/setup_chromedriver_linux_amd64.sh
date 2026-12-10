#!/usr/bin/env bash
# Downloads latest stable chromedriver (Linux x64) for local testing and CI

set -e

VERSION_URL="https://googlechromelabs.github.io/chrome-for-testing/LATEST_RELEASE_STABLE"
DRIVER_URL_BASE="https://storage.googleapis.com/chrome-for-testing-public"

CHROME_DRIVER_VERSION=$(curl -fsSL "$VERSION_URL")
echo "Downloading chromedriver $CHROME_DRIVER_VERSION (linux64)..."
curl -fsSL -o chromedriver.zip "${DRIVER_URL_BASE}/${CHROME_DRIVER_VERSION}/linux64/chromedriver-linux64.zip"
unzip -o chromedriver.zip -d .
chmod +x chromedriver-linux64/chromedriver
mv chromedriver-linux64/chromedriver ./chromedriver
rm -rf chromedriver.zip chromedriver-linux64

echo "chromedriver downloaded as ./chromedriver."

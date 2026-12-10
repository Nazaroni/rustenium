#!/usr/bin/env bash
# Downloads latest stable chromedriver (MacOS arm64, Apple Silicon) for local testing

set -e

VERSION_URL="https://googlechromelabs.github.io/chrome-for-testing/LATEST_RELEASE_STABLE"
DRIVER_URL_BASE="https://storage.googleapis.com/chrome-for-testing-public"

CHROME_DRIVER_VERSION=$(curl -fsSL "$VERSION_URL")
echo "Downloading chromedriver $CHROME_DRIVER_VERSION (mac-arm64)..."
curl -fsSL -o chromedriver.zip "${DRIVER_URL_BASE}/${CHROME_DRIVER_VERSION}/mac-arm64/chromedriver-mac-arm64.zip"
unzip -o chromedriver.zip -d .
chmod +x chromedriver-mac-arm64/chromedriver
mv chromedriver-mac-arm64/chromedriver ./chromedriver
rm -rf chromedriver.zip chromedriver-mac-arm64

echo "chromedriver for MacOS arm64 downloaded as ./chromedriver."

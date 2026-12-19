#!/usr/bin/env bash
set -euo pipefail

APP_NAME="rpg_ai"
TARGET="x86_64-pc-windows-gnu"
DIST_DIR="dist/${APP_NAME}_windows"
ZIP_NAME="${APP_NAME}_windows.zip"

echo "==> Compilando para Windows (${TARGET})..."
RUSTFLAGS="-C target-feature=+crt-static" cargo build --release --target "${TARGET}"

echo "==> Empacotando executável e assets..."
rm -rf "${DIST_DIR}" "${ZIP_NAME}"
mkdir -p "${DIST_DIR}"

cp "target/${TARGET}/release/${APP_NAME}.exe" "${DIST_DIR}/"
cp -r assets "${DIST_DIR}/"

(cd dist && zip -r "../${ZIP_NAME}" "${APP_NAME}_windows")

echo "✅ Pacote Windows gerado com sucesso: ${ZIP_NAME}"

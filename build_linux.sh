#!/usr/bin/env bash
set -euo pipefail

APP_NAME="rpg_ai"
DIST_DIR="dist/${APP_NAME}_linux"
ZIP_NAME="${APP_NAME}_linux.zip"

echo "==> Compilando para Linux (nativo)..."
cargo build --release

echo "==> Empacotando executável e assets..."
rm -rf "${DIST_DIR}" "${ZIP_NAME}"
mkdir -p "${DIST_DIR}"

cp "target/release/${APP_NAME}" "${DIST_DIR}/"
chmod +x "${DIST_DIR}/${APP_NAME}"
cp -r assets "${DIST_DIR}/"

(cd dist && zip -r "../${ZIP_NAME}" "${APP_NAME}_linux")

echo "✅ Pacote Linux gerado com sucesso: ${ZIP_NAME}"

#!/usr/bin/env bash
# Compila Pangea a WebAssembly y deja en una carpeta los ficheros del espacio de Kunobi.
# Uso: build-tools/empaquetar_kunobi.sh [carpeta de salida]   (por defecto dist/kunobi)
# Requisitos: rustup target add wasm32-unknown-unknown
#             cargo install wasm-bindgen-cli --version 0.2.100   (la misma versión que Cargo.lock)
set -euo pipefail
cd "$(dirname "$0")/.."
OUT="${1:-dist/kunobi}"

cargo build --profile wasm-release --target wasm32-unknown-unknown --features asset_tar
wasm-bindgen --target web --no-typescript --out-name pangea --out-dir target/wasm-bindgen \
  target/wasm32-unknown-unknown/wasm-release/pangea.wasm

mkdir -p "$OUT/assets"
gzip -9 -c target/wasm-bindgen/pangea_bg.wasm > "$OUT/assets/pangea_bg.wasm.gz"
cp target/wasm-bindgen/pangea.js "$OUT/assets/pangea.js"
tar -cf - -C assets . | gzip -9 > "$OUT/assets/assets.tar.gz"
cp kunobi/index.mdx kunobi/Pangea.jsx "$OUT/"
cp LICENSE "$OUT/LICENSE.txt"

echo "Listo en $OUT:"
ls -l "$OUT" "$OUT/assets"

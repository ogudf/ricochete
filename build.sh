#!/bin/sh
# Compila o jogo e monta a pasta docs/ (publicada no GitHub Pages)
set -e
cd "$(dirname "$0")"
cargo build --release --target wasm32-unknown-unknown
mkdir -p docs
cp web/* docs/
cp target/wasm32-unknown-unknown/release/ricochete.wasm docs/
touch docs/.nojekyll

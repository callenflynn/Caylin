#!/usr/bin/env bash
set -euo pipefail
if command -v rustup >/dev/null 2>&1; then
  rustup toolchain install stable --profile minimal
  cargo +stable build --release
else
  cargo build --release
fi
printf '\nBuilt:\n  %s\n' "$PWD/target/release/caylin"

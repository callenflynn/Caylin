#!/usr/bin/env bash
set -euo pipefail
cargo build --release
printf '\nBuilt:\n  %s\n' "$PWD/target/release/caylin"

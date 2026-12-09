#!/usr/bin/env bash
set -euo pipefail
cargo build --release
go build -o cmd/caylinctl/caylinctl ./cmd/caylinctl
printf '\nBuilt:\n  %s\n  %s\n' "$PWD/target/release/caylin" "$PWD/cmd/caylinctl/caylinctl"

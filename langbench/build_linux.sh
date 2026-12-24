#!/bin/bash
# Builds the Rust versions of langbench for Linux, into out/langbench.
#   CARGO="cargo +TOOLCHAIN" bash langbench/build_linux.sh
set -euo pipefail
PROJECT=$(cd "$(dirname "$0")/.." && pwd)
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$HOME/.cache/diskmap-target} RUSTFLAGS="-C target-cpu=x86-64-v3"
mkdir -p "$PROJECT/out/langbench"
build() {
  ${CARGO:-cargo} build --quiet --locked --profile "$1" -p langbench --manifest-path "$PROJECT/Cargo.toml" "${@:3}"
  cp "$CARGO_TARGET_DIR/$1/langbench" "$PROJECT/out/langbench/rust-$2"
}
build usual usual
build usual mimalloc --features mimalloc
build release checked

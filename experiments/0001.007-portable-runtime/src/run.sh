#!/usr/bin/env bash
# Run from this experiment directory; no installation or system mutation.
set -euo pipefail
export CARGO_BUILD_JOBS=4
mkdir -p raw
printf '%s\n' "$$" > raw/reproduce-shell.pid
python3 src/generate.py
for version in 1 2; do
  clang --target=wasm32 -O3 -nostdlib -DVERSION="$version" \
    -Wl,--no-entry -Wl,--export-all -Wl,--initial-memory=131072 \
    -Wl,--max-memory=131072 -Wl,--strip-all \
    src/control.c -o "generated/v$version-clang.wasm" &
  compiler_pid=$!
  printf '%s\n' "$compiler_pid" >> raw/reproduce-compiler-pids.txt
  wait "$compiler_pid"
done
cargo build --release --locked > raw/reproduce-build.log 2>&1 &
build_pid=$!
printf '%s\n' "$build_pid" > raw/reproduce-build.pid
wait "$build_pid"
target/release/fire-portable-experiment --generate
python3 src/measure.py
python3 src/summarize.py
python3 src/metadata.py

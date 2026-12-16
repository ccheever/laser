#!/bin/bash
set -eu
cd "$(dirname "$0")/../.."
clang -std=c11 -O3 -ffp-contract=off -c "$S/integration/operation.c" -o "$S/operation.o"
ar rcs "$S/liboperation.a" "$S/operation.o"
python3 oracle/adapter/overlay.py
bash oracle/adapter/extra.sh
cd "$S/overlay"
cargo test --target-dir "$S/integrated-target" --release --offline --locked -p exact-operation -- --test-threads=1 > "$S/own.log" 2>&1 || { tail -60 "$S/own.log"; exit 1; }
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
cargo test --target-dir "$S/integrated-target" --offline --locked -p exact-agent-mcp -- --test-threads=1 > "$S/dependent.log" 2>&1 || { tail -60 "$S/dependent.log"; exit 1; }
grep 'test result:' "$S/own.log" "$S/dependent.log"

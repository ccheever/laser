#!/usr/bin/env bash
set -eu
# Do not feed LLVM bitcode from the workspace's thin-LTO profile to ld64.
CARGO_PROFILE_RELEASE_LTO=off cargo build --target-dir "$S/pilot-build" --offline --locked --manifest-path "$LASER_TREE/Cargo.toml" --release -p laser-pilot -p laser-ir -p laser-syntax --message-format=json > "$S/pilot.jsonl"
python3 oracle/link.py "$S/pilot.jsonl" laser_ir,laser_pilot,laser_syntax -O oracle/pilot.rs -o "$S/pilot"
"$S/pilot" "$S/tests.lsrk"

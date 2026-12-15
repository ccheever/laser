#!/usr/bin/env bash
set -eu
python3 oracle/link.py "$S/gpu.jsonl" exact_gpu_manifest,exact_gpu_device -O oracle/runner.rs \
    --crate-type=staticlib --print=native-static-libs -o "$S/librunner.a" 2>"$S/runner-build.log" || {
    cat "$S/runner-build.log" >&2
    exit 1
}
sed -n 's/^note: native-static-libs: //p' "$S/runner-build.log" > "$S/native-libs"
test -s "$S/native-libs"
touch "$S/include-boundaries"

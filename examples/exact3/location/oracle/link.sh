#!/usr/bin/env bash
set -eu
export LOC_BINDINGS="$S/native/location.rs"
clang -std=c11 -O3 -ffp-contract=off -c "$S/native/location.c" -o "$S/location.o"
python3 oracle/rust.py "$1"

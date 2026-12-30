#!/bin/sh
# Release build: sh build.sh [FOLDER] writes FOLDER/shuttle.dylib (default: here).
set -eu
cd "$(dirname "$0")"
out=${1:-.}
RUSTUP_TOOLCHAIN=1.100.1 rustc --edition=2024 --crate-name=shuttle --crate-type=lib --emit=obj \
    --target=aarch64-apple-darwin \
    -C opt-level=3 -C codegen-units=1 -C panic=abort -C overflow-checks=yes \
    -C debug-assertions=no shuttle.rs -o "$out/shuttle.o"
clang -target arm64-apple-macos13 -dynamiclib -Wl,-install_name,@rpath/shuttle.dylib \
    "$out/shuttle.o" -o "$out/shuttle.dylib"

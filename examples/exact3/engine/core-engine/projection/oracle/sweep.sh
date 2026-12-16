#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/ce-projection/sweep"
mkdir -p "$TMPDIR/bin"
ln -sfn "$(rustc --print target-libdir)/../bin/rust-lld" "$TMPDIR/bin/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
export PATH="$TMPDIR/bin:$PATH"
export CE_PROJECTION_ENGINE="$(cd .. && pwd)"
export CE_PROJECTION_NODE="$(node -p process.execPath)"
for name in "$@"; do
    tmp=$(mktemp -d "$TMPDIR/sample.XXXXXX")
    kmutate --timeout 240 "$name.lsrk" --root . --run "python3 -B oracle/sweep.py $name" --out "$tmp/$name.tsv" || test -s "$tmp/$name.tsv"
    mv "$tmp/$name.tsv" "$TMPDIR/$name.tsv"
    rmdir "$tmp"
done

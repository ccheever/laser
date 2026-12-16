#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -eu
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?}/rust}"
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/ce-projection/sweep"
mkdir -p "$TMPDIR/bin"
ln -sfn "$(rustc --print target-libdir)/../bin/rust-lld" "$TMPDIR/bin/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
export PATH="$TMPDIR/bin:$PATH"
export CE_PROJECTION_ENGINE="$(cd .. && pwd)"
for name in "$@"; do
    kmutate --timeout 90 "$name.lsrk" --root . --run "python3 -B oracle/sweep.py $name" --out "$TMPDIR/$name.tsv" || test -s "$TMPDIR/$name.tsv"
done

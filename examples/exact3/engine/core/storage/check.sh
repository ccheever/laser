#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export STORE="$PWD"
export CORE="$(cd .. && pwd)"
export RUST_TREE="${RUST_TREE:-$CORE/../../../../../rust}"
export RUST_TREE="$(cd "$RUST_TREE" && pwd)"
export TMPDIR="$CARGO_TARGET_DIR/core-work"
mkdir -p "$TMPDIR"
if [[ ${1:-} == vectors ]]; then
    cd "${STORE_VECTORS:?Set STORE_VECTORS to an empty scratch directory}"
else
    cd "$(mktemp -d "$TMPDIR/storage.XXXXXXXX")"
fi
pwd
(cd "$RUST_TREE" && cargo build --offline --locked -p exact-core)
export RUSTC="$(cd "$RUST_TREE" && rustup which rustc)"
export CORE_PRIVATE_MODULES="$PWD/modules.rs"
for m in slot directory shared; do
    printf '#[path="%s/engine/core/src/%s.rs"] mod %s;\n' "$RUST_TREE" "$m" "$m"
done > modules.rs
"$RUSTC" --edition=2021 --cfg test -C opt-level=1 -C debug-assertions=yes -C panic=abort \
    --extern exact_core="$CARGO_TARGET_DIR/debug/libexact_core.rlib" "$STORE/oracle/generate.rs" -o gen
./gen
if [[ ${1:-} == vectors ]]; then exit 0; fi
exec python3 -u "$STORE/oracle/replay.py"

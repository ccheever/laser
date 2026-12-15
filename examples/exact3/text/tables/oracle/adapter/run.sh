#!/bin/bash
set -eu
src="$TT_ROOT/oracle/adapter"
cd "$TMPDIR"
llvm-ar rcsD libtables.a tables.o
python3 "$src/workspace.py"
bash "$src/runtime.sh"
cd integrated
export CARGO_ENCODED_RUSTFLAGS="-Lnative=$TMPDIR"
cp "$src/Cargo.lock" .
echo "Integrated crate"
cargo test --offline --locked -p exact-text-tables
echo "Integrated engine"
cargo test --offline --locked -p exact-text
echo "Integrated reconstructed"
EXACT_UCD_DIR="$TMPDIR/reconstructed" cargo test --offline --locked \
    -p exact-text-tables --test ucd_roundtrip unicode_full -- --ignored --nocapture
if [[ -n "$(printenv EXACT_UCD_DIR || true)" ]]; then
    echo "Integrated official"
    cargo test --offline --locked -p exact-text-tables --test ucd_roundtrip unicode_full -- --ignored --nocapture
fi

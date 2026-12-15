#!/bin/bash
set -euo pipefail
export CT_ABI="$d" CT_TRACE="$d/calls.tsv"
: > "$CT_TRACE"
if [[ ! -d "$d/tree" ]]; then
    mkdir -p "$d/tree"
    (cd "$RUST_TREE" && tar --exclude=.git --exclude=target -cf - .) | (cd "$d/tree" && tar xf -)
fi
cd "$d/tree"
python3 "$src/oracle/adapter/install.py"
python3 "$src/oracle/remaining.py" >"$d/remaining.tsv"
diff -qr "$RUST_TREE/text/coretext/tests" text/coretext/tests
diff -qr "$RUST_TREE/apple" apple
cargo test --offline --locked --no-fail-fast -p exact-text-coretext -p exact-apple-session --features exact-apple-session/tier2-text

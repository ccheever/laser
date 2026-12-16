#!/usr/bin/env bash
# Replay the committed provider cases against the K in this directory.
# Run from a crate copy (kmutate runs it in each mutant copy). It joins
# the K, builds the static library, links the providers example of the
# staged K-backed crate and compares its answers with the Rust answers
# in oracle/provider-cases.txt. Needs LASER, CARGO_TARGET_DIR, and the
# staged crate and assets that check.sh leaves in $CARGO_TARGET_DIR/intl-check.
set -eu
check="$CARGO_TARGET_DIR/intl-check"
work="$(mktemp -d "${TMPDIR:-/tmp}/intl-corpus.XXXXXX")"
trap 'rm -rf "$work"' EXIT
python3 -B -c "import sys; sys.path.insert(0,'oracle'); from mutate import FILES, combine; open('$work/format.lsrk','w').write(combine(FILES))"
"$LASER" build "$work/format.lsrk" --release --target=native64 --emit-abi "$work" --static-lib "$work/libformat_k.a" > "$work/build.log" 2>&1
# kmutate runs jobs side by side: link and copy the binary under a lock
# so that each job replays its own K.
(
    flock 9
    cp oracle/providers.rs "$check/integrated/intl/examples/providers.rs"
    INTL_WORK="$work" CARGO_TARGET_DIR="$check/corpus-target" cargo build -q --offline --locked --release \
        --manifest-path "$check/integrated/Cargo.toml" --example providers
    cp "$check/corpus-target/release/examples/providers" "$work/providers"
) 9> "$check/corpus.lock"
cut -d' ' -f1 oracle/provider-cases.txt > "$work/list"
INTL_DATA="$check/data" INTL_LIST="$work/list" "$work/providers" compare \
    < oracle/provider-cases.txt > "$work/out" 2> "$work/err" || { tail -5 "$work/err" >&2; exit 1; }
cat "$work/out"

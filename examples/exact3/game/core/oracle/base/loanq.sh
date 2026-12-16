#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/loanq_fixture.py")
cp "$g/oracle/base/loanq.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc -C debug-assertions=yes --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/loanq.rs" -o "$out/loanq"
LOANQ_ABI="$out/shared/loanq-abi/loanq_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/loanq_client.rs" -Lnative="$out/shared" -lstatic=loanq -o "$out/loanq-client"
cd "$out"
./loanq > loanq-rust.txt 2> loanq-input.txt
cmp "$g/oracle/base/loanq-input.txt" loanq-input.txt
cmp "$g/oracle/base/loanq.txt" loanq-rust.txt
./loanq-client > loanq-k.txt
cmp loanq-rust.txt loanq-k.txt
for fault in skip replace; do
    GC_LOANQ_CONTROL="$fault" ./loanq-client > "loanq-$fault.txt"
    if cmp -s loanq-rust.txt "loanq-$fault.txt"; then
        echo "accepted loanq $fault" >&2
        exit 1
    fi
    echo "refused loanq $fault"
done

#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/tickets_fixture.py")
cp "$g/oracle/base/tickets.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_store="$(cat "$out/tickets-store")" \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/tickets.rs" -o "$out/tickets"
TICKETS_ABI="$out/shared/tickets-abi/tickets_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/tickets_client.rs" -Lnative="$out/shared" -lstatic=tickets -o "$out/tickets-client"
cd "$out"
./tickets > tickets-rust.txt 2> tickets-input.txt
cmp "$g/oracle/base/tickets-input.txt" tickets-input.txt
cmp "$g/oracle/base/tickets.txt" tickets-rust.txt
./tickets-client > tickets-k.txt
cmp tickets-rust.txt tickets-k.txt
for fault in skip replace; do
    GC_TICKETS_CONTROL="$fault" ./tickets-client > "tickets-$fault.txt"
    if cmp -s tickets-rust.txt "tickets-$fault.txt"; then
        echo "accepted tickets $fault" >&2
        exit 1
    fi
    echo "refused tickets $fault"
done

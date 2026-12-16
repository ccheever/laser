#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/calls_fixture.py")
cp "$g/oracle/base/registration.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/registration.rs" -o "$out/registration"
REGISTRATION_ABI="$out/shared/registration-abi/registration_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/registration_client.rs" -Lnative="$out/shared" -lstatic=registration -o "$out/registration-client"
cd "$out"
./registration > registration-rust.txt
cmp "$g/oracle/base/registration.txt" registration-rust.txt
./registration-client > registration-k.txt
cmp registration-rust.txt registration-k.txt
for fault in skip replace; do
    GC_REGISTRATION_CONTROL="$fault" ./registration-client > "registration-$fault.txt"
    if cmp -s registration-rust.txt "registration-$fault.txt"; then
        echo "accepted registration $fault" >&2
        exit 1
    fi
    echo "refused registration $fault"
done

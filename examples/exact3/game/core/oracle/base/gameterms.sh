#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/gameterms_fixture.py")
cp "$g/oracle/base/gameterms.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/gameterms.rs" -o "$out/gameterms"
GAMETERMS_ABI="$out/shared/gameterms-abi/gameterms_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/gameterms_client.rs" -Lnative="$out/shared" -lstatic=gameterms -o "$out/gameterms-client"
cd "$out"
./gameterms > gameterms-rust.txt 2> gameterms-input.txt
cmp "$g/oracle/base/gameterms-input.txt" gameterms-input.txt
cmp "$g/oracle/base/gameterms.txt" gameterms-rust.txt
./gameterms-client > gameterms-k.txt
cmp gameterms-rust.txt gameterms-k.txt
for fault in skip replace; do
    GC_GAMETERMS_CONTROL="$fault" ./gameterms-client > "gameterms-$fault.txt"
    if cmp -s gameterms-rust.txt "gameterms-$fault.txt"; then
        echo "accepted gameterms $fault" >&2
        exit 1
    fi
    echo "refused gameterms $fault"
done

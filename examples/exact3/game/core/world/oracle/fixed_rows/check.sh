#!/bin/bash
set -euo pipefail
out=${1:?World work directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
mkdir "$out/fixed_rows"
cd "$out/fixed_rows"
work=$PWD
mapfile -t libs < "$out/libs"
# Read the physical slots from the real declaration collected by columns.
python3 - <<'PY'
from pathlib import Path
lines = [line.split() for line in Path('../columns.txt').read_text().splitlines()]
schemas = {tuple(row[3:]) for row in lines if row[2]=='6'}
(saved,) = schemas
assert len(saved) == 18
Path('saved.txt').write_text(' '.join(saved)+'\n')
PY
for suite in record generated; do
    {
        echo 'use exact_game_core::*;'
        if [[ $suite == record ]]; then echo 'use exact_game_core::data::encode;'; fi
        sed '/^    #\[test\]/,$d' "$here/../columns/seed.rs"
        cat "$here/$suite.rs"
    } > "$suite.rs"
    if [[ $suite == generated ]]; then
        python3 "$here/assemble.py"
        "$LASER" build multi.lsrk --release --lean --target=native64 --emit-abi abi --static-lib libmulti.a > build.log
        libs+=("-Lnative=$work" -lstatic=multi)
    fi
    (
        cd "$RUST_TREE/game"
        CARGO_PKG_NAME=exact-game-core GC_ABI="$work/abi/multi.rs" rustc --edition 2021 \
            -O -C overflow-checks=yes -C codegen-units=1 --crate-name columns \
            --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
            "${libs[@]}" "$work/$suite.rs" -o "$work/$suite"
    )
    if [[ $suite == record ]]; then
        ./record 2> panic.log | tee record.log
        sha256sum -c "$here/rows.sha256"
    else
        ./generated | tee counts.json
    fi
done
"$LASER" test tests.lsrk --target=native64 | tee tests.log
"$LASER" build driver.lsrk --release --lean --target=wasm32 -o driver.wasm
node "$here/wasm.mjs" | tee wasm.log
python3 "$here/../sweep.py" "$here/mutate.py" -- tests.lsrk "$here/check.sh" | tee mutations.log

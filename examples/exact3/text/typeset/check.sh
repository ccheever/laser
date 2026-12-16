#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
source oracle/env.sh typeset
export PYTHONDONTWRITEBYTECODE=1
python3 - <<'BASE'
import hashlib
from pathlib import Path
base = Path('vendor/base')
assert (base/'SNAPSHOT').read_text().strip() == '007'
assert hashlib.sha256((base/'text.lsrk').read_bytes()).hexdigest() == 'dc0a4d870ca6474b0e65019bef5210c809c309cb76709fe9351e403344cee866'
BASE
if [ -f ../../base/refresh.py ]; then python3 ../../base/refresh.py vendor/base; fi
cat vendor/base/text.lsrk oracle/base_text_tests.lsrk > "$d/base_replay.lsrk"
if [ "${1:-}" != k-only ]; then
    : "${RUST_TREE:?}"
    rustc -Vv | tee "$d/rustc.log"
    cargo -V | tee "$d/cargo.log"
    bash oracle/workspace.sh typeset | tee "$d/reference.log"
    mkdir -p "$d/src/bin"
    cp oracle/record.rs "$d/src/bin/"
    cp oracle/memory.rs "$d/src/"
    mkdir -p "$d/src/adapter"
    cp oracle/adapter/*.rs "$d/src/adapter/"
    cp oracle/adapter/pack.rs oracle/audit.rs oracle/generated.rs "$d/src/"
    rustc -O --edition 2021 oracle/unicode.rs -o "$d/unicode"
    "$d/unicode" > "$d/printable.lsrk"
    python3 oracle/unicode_check.py | tee "$d/unicode.log"
fi
python3 oracle/join.py "$d/typeset.lsrk"
cd "$d"
if [ "${1:-}" != bench ]; then
    if [ "${1:-}" != k-only ]; then
        python3 "$src/oracle/harvest.py"
        cargo run --offline --locked --release --bin record
        python3 "$src/oracle/embed.py" TYPESET
        gzip -dc "$src/oracle/vectors.bin.gz" | cmp - vectors.bin
        cmp "$src/oracle/vectors.lsrk" vectors.lsrk
        gzip -dc "$src/oracle/objects.txt.gz" | cmp - objects.txt
    fi
    cat typeset.lsrk "$src/tests.lsrk" "$src/oracle/vectors.lsrk" "$src/oracle/replay.lsrk" > replay.lsrk
    "$LASER" test replay.lsrk base_replay.lsrk --target=native64 --json | tee replay.log
    for target in native64 wasm32; do
        "$LASER" verify typeset.lsrk --target="$target" --lean > "$target.verify"
        grep "LEAN CHECKED" "$target.verify"
    done
    for unit in replay base_replay; do
        "$LASER" build "$unit.lsrk" --target=wasm32 --release --lean -o "$unit.wasm" > "$unit.build"
        node "$src/oracle/wasm.cjs" "$unit.wasm"
    done | tee wasm.log
    python3 "$src/oracle/results.py" replay.lsrk base_replay.lsrk
fi
"$LASER" build typeset.lsrk --target=native64 --release --lean --emit-abi "$K_ABI" --static-lib "$K_ABI/libtypeset.a" > native.log
if [ "${1:-}" = k-only ]; then exit 0; fi
rustc --edition 2021 -O --crate-type rlib --crate-name laser_typeset "$K_ABI/typeset.rs" -Lnative="$K_ABI" -lstatic=typeset --out-dir "$K_ABI"
touch src/main.rs
cargo rustc --offline --locked --release --bin typeset-oracle -- --extern laser_typeset="$K_ABI/liblaser_typeset.rlib"
"$CARGO_TARGET_DIR/release/typeset-oracle" "$@" | tee diff.log
if [ "${1:-}" = bench ]; then
    cargo rustc --offline --locked --release --bin typeset-oracle -- --cfg meter -Aunreachable_code --extern laser_typeset="$K_ABI/liblaser_typeset.rlib"
    "$CARGO_TARGET_DIR/release/typeset-oracle" bench
    exit
fi
python3 "$src/oracle/reach.py" typeset | tee reach.log
python3 "$src/oracle/mutate.py" | tee mutations.log
bash "$src/oracle/integrate.sh" | tee integration.log
python3 "$src/oracle/evidence.py" "$src"

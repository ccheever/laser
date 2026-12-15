#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd)"
export S="$(mktemp -d "$CARGO_TARGET_DIR/game_data.XXXXXX")"
export TMPDIR="$S"
echo "$S"
if [[ -n ${KPORT:-} && -r $KPORT/compiler-pin ]]; then
    cp "$KPORT/compiler-pin" "$S/compiler-pin"
    cp "$KPORT/exact3-pin" "$S/exact3-pin"
else
    printf '%s\n' "${COMPILER_PIN:-dc92ac9bdf9c69cb80b57c2959c232341494323a}" > "$S/compiler-pin"
    printf '%s\n' "${EXACT3_PIN:-fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f}" > "$S/exact3-pin"
fi
# Only selected definitions of the unmodified snapshots enter the join.
sed '/^\/\/ Case data/,$d' vendor/base/001/text.lsrk > "$S/gd.lsrk"
python3 oracle/base.py >> "$S/gd.lsrk"
cat $(cat modules) >> "$S/gd.lsrk"
python3 oracle/audit.py "$S/gd.lsrk"
if [[ ${1:-} == build ]]; then
    "$LASER" build "$S/gd.lsrk" --release --lean --target=native64 --emit-abi "$S/abi"
    "$LASER" build "$S/gd.lsrk" --release --lean --target=wasm32 --wasm-ld-arg -z --wasm-ld-arg stack-size=1048576 -o "$S/gd.wasm"
    exit
fi
: "${RUST_TREE:?Set RUST_TREE to the Exact3 checkout}"
export RUST_TREE="$(cd "$RUST_TREE" && pwd)"
if [[ ${1:-} == bench ]]; then
    (source oracle/bench.sh)
    exit
fi
trap 'python3 oracle/evidence.py "$?"' EXIT
(cd "$RUST_TREE/game"; cargo test -p exact-game-data --offline --locked) > "$S/stock.log"
(source oracle/vectors.sh)
python3 oracle/replay.py
cat "$S/gd.lsrk" tests/*.lsrk > "$S/private.lsrk"
cat "$S/private.lsrk" "$S/replay.lsrk" > "$S/suite.lsrk"
python3 oracle/audit.py "$S/suite.lsrk"
"$LASER" test "$S/suite.lsrk" --target=native64 | tee "$S/test.log"
(source oracle/check.sh)
(source oracle/adapter/run.sh)
python3 oracle/mutate.py > "$S/mutants.log"
grep -c '^refused' "$S/mutants.log"
if [[ -n ${KPORT:-} && -r $KPORT/compiler-pin ]]; then cmp "$KPORT/compiler-pin" "$S/compiler-pin"; fi

#!/bin/bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd -P)
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR=$(realpath "$CARGO_TARGET_DIR") LASER_CACHE_DIR=$(realpath "$LASER_CACHE_DIR")
export PYTHONDONTWRITEBYTECODE=1
work=$(mktemp -d "$CARGO_TARGET_DIR/saves.XXXXXXXX")
export TMPDIR="$work"
echo "Results in $work"
cd "$here"
while read -r part; do cat "$part"; done < join > "$work/saves.lsrk"
cd "$work"
for target in native64 wasm32; do
    "$LASER" verify saves.lsrk --lean --target="$target" --json > "$target.json"
done
"$LASER" build saves.lsrk --release --lean --target=native64 --emit-abi abi --static-lib libsaves.a > build.log
"$LASER" build saves.lsrk --release --lean --target=wasm32 -o saves.wasm
if [[ ${1:-} == build ]]; then exit; fi
pin() {
    if [[ -f ${KPORT:-.}/$1-pin ]]; then cat "$KPORT/$1-pin"; else printenv "$2"; fi
}
pin compiler COMPILER_PIN > compiler
pin exact3 EXACT3_PIN > exact3
cd "${RUST_TREE:?}/game"
cargo build --offline --locked --release -p exact-game-core -p exact-game-drift --message-format=json > "$work/artifacts"
mapfile -t libs < <(python3 -c 'import json,sys,os
for d in sorted(set(os.path.dirname(f) for l in sys.stdin for f in json.loads(l).get("filenames",[]))): print("-Ldependency="+d)' < "$work/artifacts")
rel="$CARGO_TARGET_DIR/release"
if [[ ${1:-} == bench ]]; then
    export SAVES_ABI="$work/abi/saves.rs"
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 -Lnative="$work" -lstatic=saves \
        "${libs[@]}" --extern exact_game_core="$rel/libexact_game_core.rlib" \
        --extern exact_game_drift="$rel/libexact_game_drift.rlib" "$here/oracle/bench.rs" -o "$work/bench"
    /usr/bin/time -f 'peak_kib=%M' "$work/bench"
    exit
fi
rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "${libs[@]}" --extern exact_game_core="$rel/libexact_game_core.rlib" \
    --extern exact_game_drift="$rel/libexact_game_drift.rlib" \
    "$here/oracle/record.rs" -o "$work/record"
cd "$work"
./record > heads.tsv
if [[ ${1:-} == harvest ]]; then cp heads.tsv "$here/oracle/"; exit; fi
cmp heads.tsv "$here/oracle/heads.tsv"
python3 "$here/oracle/replay.py" > vectors.lsrk
cat saves.lsrk vectors.lsrk > replay.lsrk
"$LASER" test replay.lsrk | tee tests.log
sed 's/v<3/v<4/' replay.lsrk > mutant.lsrk
if "$LASER" test mutant.lsrk > mutant.log 2>&1; then exit 1; fi
grep -q 'test_gc_saves_head' mutant.log
cmp compiler <(pin compiler COMPILER_PIN)
python3 "$here/oracle/evidence.py" "$here"

#!/bin/bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd -P)
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR=$(realpath "$CARGO_TARGET_DIR") LASER_CACHE_DIR=$(realpath "$LASER_CACHE_DIR")
export PYTHONDONTWRITEBYTECODE=1
if [[ ${1:-check} != build ]]; then export RUST_TREE="$(realpath "${RUST_TREE:?}")"; fi
work=$(mktemp -d "$CARGO_TARGET_DIR/saves.XXXXXXXX")
export TMPDIR="$work"
echo "Results in $work"
cd "$here"
python3 oracle/join.py "$work/saves.lsrk"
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
printf '%s\n' "${K_PIN:-$(pin compiler COMPILER_PIN)}" > compiler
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
    python3 - "$work/bench" <<'PYBENCH'
import resource, subprocess, sys
subprocess.run([sys.argv[1]], check=True)
rss=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
print('peak_kib=',rss//1024 if sys.platform=='darwin' else rss)
PYBENCH
    exit
fi
rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "${libs[@]}" --extern exact_game_core="$rel/libexact_game_core.rlib" \
    --extern exact_game_drift="$rel/libexact_game_drift.rlib" \
    "$here/oracle/record.rs" -o "$work/record"
cd "$work"
./record > heads.tsv
rustc --edition 2021 -C overflow-checks=yes "${libs[@]}" --extern exact_game_core="$rel/libexact_game_core.rlib" \
    --extern exact_game_drift="$rel/libexact_game_drift.rlib" "$here/oracle/routes.rs" -o routes
./routes > routes.tsv
source "$here/oracle/fixtures.sh" "$here"
cd "$RUST_TREE/game"
cargo build --offline --locked -p exact-game-data
rustc --edition 2021 -C overflow-checks=yes -L dependency="$CARGO_TARGET_DIR/debug/deps" \
    --extern exact_game_data="$CARGO_TARGET_DIR/debug/libexact_game_data.rlib" "$here/oracle/work.rs" -o "$work/work"
cd "$work"
./work > work.tsv
if [[ ${1:-} == harvest ]]; then cp work.tsv write.tsv digest.tsv routes.tsv cases.tsv cuts.tsv heads.tsv "$here/oracle/"; exit; fi
cmp work.tsv "$here/oracle/work.tsv"
cmp write.tsv "$here/oracle/write.tsv"
cmp digest.tsv "$here/oracle/digest.tsv"
cmp routes.tsv "$here/oracle/routes.tsv"
cmp heads.tsv "$here/oracle/heads.tsv"
cmp cases.tsv "$here/oracle/cases.tsv"
cmp cuts.tsv "$here/oracle/cuts.tsv"
python3 "$here/oracle/replay.py" > vectors.lsrk
cat saves.lsrk vectors.lsrk > replay.lsrk
"$LASER" test replay.lsrk | tee tests.log
node "$here/oracle/wasm.mjs" | tee wasm.json
python3 "$here/oracle/seeds.py" "$LASER" > seeded
if [[ ${1:-} == differential ]]; then
    cmp compiler <(pin compiler COMPILER_PIN)
    python3 "$here/oracle/evidence.py" "$here" --differential
    exit
fi
bash "$here/oracle/adapter/run.sh" "$work"
cmp compiler <(pin compiler COMPILER_PIN)
python3 "$here/oracle/evidence.py" "$here"

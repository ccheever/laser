#!/bin/bash
set -euo pipefail
export CARGO_PROFILE_RELEASE_LTO=false
here=$(cd "$(dirname "$0")" && pwd -P)
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
: "${CARGO_TARGET_DIR:=$(mktemp -d)}"
: "${LASER_CACHE_DIR:=$CARGO_TARGET_DIR/laser-cache}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd -P) LASER_CACHE_DIR=$(cd "$LASER_CACHE_DIR" && pwd -P)
export PYTHONDONTWRITEBYTECODE=1
if [[ ${1:-check} != build ]]; then
    RUST_TREE=$(cd "${RUST_TREE:-${EXACT3_BASE:?}}" && pwd -P)
    export RUST_TREE
fi
work=$(mktemp -d "$CARGO_TARGET_DIR/saves.XXXXXXXX")
export TMPDIR="$work"
echo "Results in $work"
cd "$here"
python3 oracle/receipt.py tools > "$work/tools.json"
cp ../shared/{arguments,payload}.lsrk "$work/"
cat oracle/imports.lsrk staging.lsrk oracle/staging_tests.lsrk > "$work/standalone_test.lsrk"
bash oracle/imports.sh "$work"
python3 oracle/join.py "$work/saves.lsrk"
cd "$work"
"$LASER" test standalone_test.lsrk --target=native64 | tee standalone.log
"$LASER" build standalone_test.lsrk --release --lean --target=wasm32 -o standalone.wasm > standalone.build
node "$here/../shared/wasm.mjs" standalone | tee standalone-wasm.log
for target in native64 wasm32; do
    "$LASER" verify saves.lsrk --lean --target="$target" --json > "$target.json"
done
"$LASER" build saves.lsrk --release --lean --target=native64 --emit-abi abi --static-lib libsaves.a > build.log
"$LASER" build saves.lsrk --release --lean --target=wasm32 -o saves.wasm
if [[ ${1:-} == build ]]; then exit; fi
pin() {
    if [[ -n ${KPORT:-} && -f $KPORT/$1-pin ]]; then cat "$KPORT/$1-pin"
    elif [[ $1 == compiler ]]; then printf '%s\n' "${K_PIN:-${LASER_PIN:-${COMPILER_PIN:?}}}"
    else printenv "$2"; fi
}
printf '%s\n' "${K_PIN:-${LASER_PIN:-$(pin compiler COMPILER_PIN)}}" > compiler
pin exact3 EXACT3_PIN > exact3
(cd "$here"; python3 oracle/sweeps.py "$(cat "$work/compiler")")
cd "${RUST_TREE:?}/game"
cargo build --offline --locked --release -p exact-game-core -p exact-game-drift --message-format=json > "$work/artifacts"
python3 "$here/oracle/link.py" "$work/artifacts" exact_game_core exact_game_drift > "$work/libs"
libs=()
while IFS= read -r arg; do libs+=("$arg"); done < "$work/libs"
if [[ ${1:-} == bench ]]; then
    export SAVES_ABI="$work/abi/saves.rs"
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 -Lnative="$work" -lstatic=saves \
        "${libs[@]}" "$here/oracle/bench.rs" -o "$work/bench"
    python3 - "$work/bench" <<'PYBENCH'
import resource, subprocess, sys
subprocess.run([sys.argv[1]], check=True)
rss=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
print('peak_kib=',rss//1024 if sys.platform=='darwin' else rss)
PYBENCH
    exit
fi
rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "${libs[@]}" \
    "$here/oracle/record.rs" -o "$work/record"
cd "$work"
./record > heads.tsv
rustc --edition 2021 -C overflow-checks=yes "${libs[@]}" "$here/oracle/routes.rs" -o routes
./routes > routes.tsv
source "$here/oracle/fixtures.sh" "$here"
cd "$RUST_TREE/game"
cargo build --offline --locked -p exact-game-data --message-format=json > "$work/data-artifacts"
python3 "$here/oracle/link.py" "$work/data-artifacts" exact_game_data > "$work/data-libs"
data=()
while IFS= read -r arg; do data+=("$arg"); done < "$work/data-libs"
rustc --edition 2021 -C overflow-checks=yes "${data[@]}" "$here/oracle/work.rs" -o "$work/work"
cd "$work"
./work > work.tsv
if [[ ${1:-} == harvest ]]; then exit; fi
cmp work.tsv "$here/oracle/work.tsv"
cmp write.tsv "$here/oracle/write.tsv"
cmp digest.tsv "$here/oracle/digest.tsv"
cmp routes.tsv "$here/oracle/routes.tsv"
cmp heads.tsv "$here/oracle/heads.tsv"
cmp cases.tsv "$here/oracle/cases.tsv"
cmp cuts.tsv "$here/oracle/cuts.tsv"
export SAVES_ABI="$work/abi/saves.rs"
rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 -Lnative="$work" -lstatic=saves \
    "${libs[@]}" "$here/oracle/generated.rs" -o generated
cp "$here/oracle/generated.rs" generated.rs
cp "$here/oracle/loans.rs" loans.rs
cp "$here/oracle/adapter/declaration.rs" declaration.rs
cp "$here/oracle/adapter/display.rs" display.rs
./generated | tee generated.log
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
if [[ ${1:-check} != refresh ]]; then
    python3 "$here/oracle/receipt.py" "$here/evidence.json"
fi

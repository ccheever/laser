#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
export AR_DIR="$PWD"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export out="$(mktemp -d "$CARGO_TARGET_DIR/archives.XXXXXXXX")"
export TMPDIR="$out" PYTHONDONTWRITEBYTECODE=1
echo "$out"
(
    cd ..
    while read -r part; do cat "$part"; done < base/join
    while read -r part; do cat "$part"; done < base/data.join
    cat saves/head.lsrk
) > "$out/base"
if [[ ${1:-} == audit ]]; then
    bash oracle/audit.sh "$out/base" "$out"
    awk -F'\t' 'FNR==1 && NR!=1 {next} {print $1,$2,$3,$4,$5,$6,$8}' OFS='\t' "$out"/*.lsrk.tsv > "$out/audit.tsv"
    cmp "$out/audit.tsv" oracle/audit.tsv
    exit 0
fi
{ cat "$out/base"; while read -r part; do cat "$part"; done < join; } > "$out/archive.lsrk"
cd "$out"
for t in native64 wasm32; do
    "$LASER" verify archive.lsrk --lean --target="$t" --json > "$t.json"
done
"$LASER" build archive.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libarchive.a > build.log
"$LASER" build archive.lsrk --lean --release --target=wasm32 -o archive.wasm
[[ ${1:-} != build ]] || exit 0
: "${RUST_TREE:?}"
export GC_ABI="$out/abi/archive.rs"
profile=debug
args=()
if [[ ${1:-} == bench ]]; then profile=release; args+=(--release); fi
(cd "$RUST_TREE/game"; cargo build --locked --offline "${args[@]}" -p exact-game-core -p exact-game-durable -p exact-game-drift --message-format=json) > cargo.jsonl
python3 "$AR_DIR/oracle/libs.py" > libs
deps=()
while read -r flag; do deps+=("$flag"); done < libs
libs="$CARGO_TARGET_DIR/$profile"
flags=(--edition 2021 "${deps[@]}" --extern "exact_game_core=$libs/libexact_game_core.rlib" --extern "exact_game_durable=$libs/libexact_game_durable.rlib" --extern "exact_game_drift=$libs/libexact_game_drift.rlib")
if [[ ${1:-} == bench ]]; then
    rustc "${flags[@]}" -O -Lnative=. -lstatic=archive "$AR_DIR/oracle/bench.rs" -o bench
    python3 -c 'import subprocess,resource; subprocess.run(["./bench"],check=True);print("peak_combined_kib",resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)'
    exit 0
fi
rustc "${flags[@]}" "$AR_DIR/oracle/prefix.rs" -o prefix
./prefix > prefix.lsrk
cmp prefix.lsrk "$AR_DIR/oracle/prefix.lsrk"
node "$AR_DIR/oracle/wasm.mjs" | tee wasm.log
source "$AR_DIR/oracle/record.sh"
python3 "$AR_DIR/oracle/vectors.py"
cmp vectors.tsv "$AR_DIR/oracle/vectors.tsv"
cmp small.lsrk "$AR_DIR/oracle/small.lsrk"
cmp refusals.lsrk "$AR_DIR/oracle/refusals.lsrk"
# Cargo uses its own target tree. It can compile while the K replays run.
bash "$AR_DIR/oracle/adapter/test.sh" &
integration=$!
trap 'wait "$integration" || true' EXIT
cat archive.lsrk prefix.lsrk small.lsrk refusals.lsrk "$AR_DIR/oracle/tests.lsrk" > replay.lsrk
"$LASER" test replay.lsrk | tee replay.log
python3 "$AR_DIR/oracle/mutate.py" | tee mutations.log
source "$AR_DIR/oracle/paired.sh"
wait "$integration"
trap - EXIT
python3 "$AR_DIR/oracle/evidence.py"

#!/usr/bin/env bash
set -euo pipefail
dir=$(cd "$(dirname "$0")" && pwd)
export PYTHONDONTWRITEBYTECODE=1
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
export LASER_CACHE_DIR=$(cd "$LASER_CACHE_DIR" && pwd)
export TMPDIR="$CARGO_TARGET_DIR"
if [[ -n ${RUST_TREE:-} ]]; then export RUST_TREE=$(cd "$RUST_TREE" && pwd); fi
here=$(mktemp -d "$TMPDIR/steps.XXXXXXXX")
cd "$here"
echo "$here"
python3 "$dir/oracle/stage.py" | tee base.log
python3 "$dir/../oracle/join.py" . lex tree members cursor steps
"$LASER" verify joined.lsrk --lean --target=native64 >verify.log
grep 'LEAN ' verify.log
"$LASER" build joined.lsrk --release --lean --target=native64 --emit-abi "$here/abi" --static-lib "$here/libsteps.a" >native.log
if [[ ${1:-} != bench ]]; then
    "$LASER" build joined.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_steps_parse --wasm-export laser_cs_is_launch --wasm-export laser_cs_same_launch >wasm.log
    source "$dir/oracle/graph.sh"
fi
if [[ ${1:-} == build ]]; then exit 0; fi
: "${RUST_TREE:?}" "${EXACT3_PIN:?}"
export K_PIN=${K_PIN:-${LASER_PIN:?}}
rustc --edition 2024 --crate-name steps_ffi --crate-type rlib abi/joined.rs -O -L "$here" -l static=steps -o libsteps_ffi.rlib
source "$dir/oracle/prepare.sh"
python3 "$dir/oracle/adapter/install.py"
source "$dir/oracle/adapter/compile.sh"
if [[ ${1:-} == bench ]]; then
    python3 "$dir/oracle/bench.py" | tee bench.log
    rustc --edition 2024 -O -C panic=abort "$dir/oracle/growth.rs" "${deps[@]}" "${link[@]}" --extern "adapted=$here/libadapted.rlib" -o growth
    ./growth | tee growth.log
    exit 0
fi
(ulimit -c 0; exec python3 "$dir/oracle/adapter/bypass.py") >bypass.log &
controls=$!
trap 'kill "$controls" 2>/dev/null || true' EXIT
rustc --edition 2024 -O -C panic=abort "$dir/oracle/vectors.rs" "${deps[@]}" -o vectors
./vectors >launch.txt
cmp launch.txt "$dir/oracle/launch.txt"
python3 "$dir/oracle/replay.py" >launch_tests.lsrk
python3 "$dir/oracle/focus.py" joined.lsrk launch_tests.lsrk >tests.lsrk
python3 "$dir/oracle/test.py" tests.lsrk | tee parity.log
sed 's/tag>=2 and tag<=11/tag>2 and tag<=11/' tests.lsrk >mutant.lsrk
python3 "$dir/oracle/test.py" mutant.lsrk >mutant.log
grep -q 'FAIL test_cs_launch' mutant.log
source "$dir/oracle/compare.sh"
python3 "$dir/oracle/freeze.py"
source "$dir/oracle/parity.sh"
source "$dir/oracle/seed.sh"
wait "$controls"
trap - EXIT
cat bypass.log
node "$dir/oracle/wasm.js" joined.wasm | tee wasm-test.log
node "$dir/oracle/wasm.js" graph.wasm | tee graph-test.log
cmp wasm-test.log graph-test.log
for binary in joined.wasm graph.wasm; do
    (cd extra; node "$dir/oracle/wasm.js" "$here/$binary") | tee "$binary.extra.log"
    (cd "$dir"; node oracle/limits.js "$here/$binary") | tee "$binary.limits.log"
done
(source "$dir/oracle/generate.sh") &
paired=$!
trap 'kill "$paired" 2>/dev/null || true' EXIT
source "$dir/oracle/adapter/run.sh"
wait "$paired"
trap - EXIT
if [[ ${1:-} == mutate ]]; then
    mkdir mutation
    (source "$dir/oracle/mutate.sh") 2>&1 | tee mutations.log
    export STEPS_MUTATION_RUN=rerun
else
    python3 "$dir/oracle/audit.py" | tee mutations.log
    export STEPS_MUTATION_RUN=recorded
fi
python3 "$dir/oracle/evidence.py"

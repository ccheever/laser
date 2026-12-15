#!/usr/bin/env bash
source /home/ccheever/k-port/lanes/js-value/lane-env.sh
set -euo pipefail
ulimit -c 0
cd "$LANE_ROOT/laser/examples/exact3/js/value"
d="$LANE_ROOT/scratch"
mkdir -p "$d"
export TMPDIR="$d" PYTHONDONTWRITEBYTECODE=1
export PATH="$d:$PATH"
ln -sf "$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld/wasm-ld" "$d/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
cat types.lsrk codec.lsrk index.lsrk decimal.lsrk store.lsrk number.lsrk parse.lsrk json.lsrk plan.lsrk decode.lsrk encode.lsrk declared.lsrk native.lsrk unicode.lsrk diagnostic.lsrk project.lsrk tree.lsrk rows.lsrk layout.lsrk slab.lsrk writer.lsrk boundary.lsrk oracle/{access,wire,replay}.lsrk > "$d/value.lsrk"
# Duplicate declarations may otherwise be accepted silently in a join.
duplicates=$(grep -hoE '^(pub )?(fn|const|record|sum|owner) +[A-Za-z_][A-Za-z_0-9]*' "$d/value.lsrk" oracle/adapter/transfer.lsrk | awk '{print $NF}' | sort | uniq -d)
if [[ -n "$duplicates" ]]; then
    printf 'Duplicate K names\n%s\n' "$duplicates" >&2
    exit 1
fi
build_native() {
    "$LASER" build "$d/value.lsrk" --target=native64 --release --lean --emit-abi "$d" --static-lib "$d/libjv.a" --json > "$d/native.json"
}
if [[ ${1:-} == bench ]]; then
    build_native
    bash oracle/link.sh bench
    "$d/run_bench"
    exit
fi
cat "$KPORT/compiler-pin" > "$d/compiler-pin"
(cd "$LANE_ROOT/rust" && cargo test --offline --locked --release -p exact-js-value) > "$d/rust.log" 2>&1
python3 oracle/cases.py
bash oracle/link.sh harvest
"$d/run_harvest" "$d/vectors"
python3 oracle/replay.py
cat "$d/value.lsrk" "$d/batches.lsrk" > "$d/check.lsrk"
pids=()
# Let siblings drain on a failure so another check can reuse scratch.
trap 'wait' EXIT
for group in writer reader shapes; do
    "$LASER" test "$d/$group.lsrk" --target=native64 --json > "$d/$group.json" &
    pids+=("$!")
done
"$LASER" test "$d/check.lsrk" --target=native64 --json | tee "$d/tests.json"
python3 oracle/mutate.py
"$LASER" verify "$d/value.lsrk" --lean --target=native64 --json > "$d/verify.json"
build_native
bash oracle/link.sh value
"$d/run_value" "$d/vectors" | tee "$d/diff.log"
bash oracle/sanitize.sh | tee "$d/san.log"
for pid in "${pids[@]}"; do wait "$pid"; done
trap - EXIT
cat "$d"/{writer,reader,shapes}.json
bash oracle/adapter/test.sh > "$d/adapter.log" 2>&1
cat types.lsrk index.lsrk > "$d/index.lsrk"
"$LASER" build "$d/index.lsrk" --target=wasm32 --release --lean -o "$d/index.wasm"
node oracle/wasm.js "$d/index.wasm"
if "$LASER" build "$d/value.lsrk" --target=wasm32 --release --lean -o "$d/value.wasm" > "$d/wasm.log" 2>&1; then
    echo 'Full Wasm now builds. Update the Wasm driver.' >&2
    exit 1
fi
grep -m1 'LaserArena' "$d/wasm.log"
cmp "$d/compiler-pin" "$KPORT/compiler-pin"
python3 oracle/evidence.py

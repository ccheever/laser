#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
ulimit -c 0
cd "$(dirname "$0")"
export CARGO_TARGET_DIR="$(realpath -m "$CARGO_TARGET_DIR")"
export JV_OUT="$CARGO_TARGET_DIR/js-value"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-.}/rust}"
d="$JV_OUT"
mkdir -p "$d"
export TMPDIR="$d" PYTHONDONTWRITEBYTECODE=1
export PATH="$d:$PATH"
ln -sf "$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld/wasm-ld" "$d/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
base=vendor/base/003
tail -n +2 "$base/number.lsrk" > "$d/number.lsrk"
# Leave out the unrelated Unicode case conversion tables.
sed '/^const BASE_PAIRS/,$d' "$base/text.lsrk" > "$d/utf8.lsrk"
cat "$base/fields.lsrk" "$d/number.lsrk" "$d/utf8.lsrk" types.lsrk codec.lsrk index.lsrk store.lsrk number.lsrk parse.lsrk json.lsrk plan.lsrk shapes.lsrk decode.lsrk encode.lsrk declared.lsrk native.lsrk unicode.lsrk diagnostic.lsrk project.lsrk tree.lsrk transfer.lsrk objects.lsrk rows.lsrk session.lsrk layout.lsrk slab.lsrk writer.lsrk boundary.lsrk oracle/{access,wire,replay}.lsrk > "$d/value.lsrk"
python3 oracle/audit.py "$d/value.lsrk" oracle/abi.lsrk
build_native() {
    "$LASER" build "$d/value.lsrk" --target=native64 --release --lean --emit-abi "$d" --static-lib "$d/libjv.a" --json > "$d/native.json"
}
if [[ ${1:-} == bench ]]; then
    build_native
    bash oracle/link.sh bench
    "$d/run_bench"
    exit
fi
if [[ ${1:-} == build ]]; then build_native; exit; fi
if [[ -n ${KPORT:-} ]]; then
    cp "$KPORT/compiler-pin" "$d/compiler-pin"
    cp "$KPORT/exact3-pin" "$d/exact3-pin"
else
    echo "${COMPILER_PIN:-378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe}" > "$d/compiler-pin"
    echo "${EXACT3_PIN:-fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f}" > "$d/exact3-pin"
fi
(cd "$RUST_TREE" && cargo test --offline --locked --release -p exact-js-value) > "$d/rust.log" 2>&1
python3 oracle/cases.py
bash oracle/link.sh harvest
"$d/run_harvest" "$d/vectors"
python3 oracle/replay.py
cat "$d/value.lsrk" oracle/abi.lsrk "$d/batches.lsrk" > "$d/check.lsrk"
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
if [[ -n ${KPORT:-} ]]; then cmp "$d/compiler-pin" "$KPORT/compiler-pin"; fi
python3 oracle/evidence.py

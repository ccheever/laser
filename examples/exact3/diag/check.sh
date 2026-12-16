#!/usr/bin/env bash
if [ -n "${CHECK_ENV:-}" ]; then source "$CHECK_ENV"; fi
set -euo pipefail
cd "$(dirname "$0")"
source oracle/env.sh
python3 oracle/snapshot.py
python3 oracle/sweep.py
python3 oracle/findings/sweep.py
unset EXACT_BLESS
export LC_ALL=C
export COMPILER_PIN=$(compiler_commit)
export RUSTC_VERSION=$(rustc --version)
export RUST_TREE=${RUST_TREE:-${EXACT3_BASE:-}}
: "${RUST_TREE:?Set RUST_TREE to the pinned Rust checkout}"
test "$(echo "$RUSTC_VERSION" | cut -d' ' -f2)" = "$(awk -F'"' '/^channel/{print $2}' "$RUST_TREE/rust-toolchain.toml")"
RUST_TREE=$(cd "$RUST_TREE" && pwd -P)
export EXACT_PIN=${EXACT3_PIN:-$(git -C "$RUST_TREE" rev-parse HEAD)}
export BINDINGS="$s/abi/port.rs"
if [ "${1:-}" = bench ]; then
    (cd oracle && bash rust.sh) > "$s/bench-reference.log" 2>&1
    touch "$s/vectors"
    python3 oracle/join.py "$s"
    bash oracle/run.sh bench
    exit
fi
rm -f "$s/evidence.json"
(cd oracle && bash rust.sh) > "$s/reference.log" 2>&1 || { tail -30 "$s/reference.log"; exit 1; }
bash oracle/harvest.sh
cmp oracle/vectors "$s/vectors"
python3 oracle/join.py "$s"
"$LASER" test "$s/replay.lsrk" --target=native64 --json | tee "$s/replay.log"
python3 oracle/mutate.py "$s" > "$s/mutation.log" || { cat "$s/mutation.log"; exit 1; }
bash oracle/run.sh | tee "$s/native.log"
bash oracle/shared/check.sh
bash oracle/shared/compare.sh | tee "$s/shared-compare.log"
bash oracle/findings/check.sh
bash oracle/findings/compare.sh | tee "$s/findings-compare.log"
for target in native64 wasm32; do
    "$LASER" verify "$s/port.lsrk" --lean --target="$target" --json > "$s/$target.json"
done
"$LASER" build "$s/port.lsrk" --lean --release --target=wasm32 -o "$s/port.wasm" | tee "$s/wasm-port.log"
"$LASER" build "$s/wasm_replay.lsrk" --lean --release --target=wasm32 -o "$s/replay.wasm" | tee "$s/wasm-build.log"
node oracle/wasm.js "$s/replay.wasm" | tee "$s/wasm.log"
adapter=0
bash oracle/adapter/run.sh > "$s/integrated.log" 2>&1 || adapter=$?
grep -E '^test result:|^error:|^test .*FAILED' "$s/integrated.log" || true
test "$COMPILER_PIN" = "$(compiler_commit)"
python3 oracle/evidence.py "$s" "$adapter"
printf 'Evidence written to %s\n' "$s/evidence.json"
exit "$adapter"

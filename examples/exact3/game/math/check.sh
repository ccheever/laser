#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
: "${RUST_TREE:?Set RUST_TREE to the pinned Exact3 root}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export RUST_TREE="$(cd "$RUST_TREE" && pwd)"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd)"
export O="$CARGO_TARGET_DIR/game-math-check"
mkdir -p "$O"
export TMPDIR="$O/" PYTHONDONTWRITEBYTECODE=1
compiler_pin() {
    if [[ -n ${KPORT:-} && -f "$KPORT/compiler-pin" ]]; then
        cat "$KPORT/compiler-pin"
    else
        printf '%s\n' "${K_PIN:?Set K_PIN to the compiler revision}"
    fi
}
GM_PIN=$(compiler_pin)
export GM_PIN
rustc --version | grep '^rustc 1\.100\.1 '
if [[ ${1:-} != bench ]]; then
    cd "$RUST_TREE/game"
    cargo test --offline --locked -p exact-game-math 2>&1 | tee "$O/reference-dev.log"
    cargo test --offline --locked --release -p exact-game-math 2>&1 | tee "$O/reference-release.log"
fi
source "$here/oracle/prepare.sh"
source "$here/oracle/adapter/tokens.sh"
source "$here/oracle/build.sh"
build_native() {
    "$LASER" build math.lsrk --target=native64 --lean --release --emit-abi native > native.log
    clang -O3 -std=c11 -ffp-contract=off -c native/math.c -o math.o
}
if [[ ${1:-} == bench ]]; then
    build_native
    compile_oracle bench -C link-arg="$O/math.o"
    python3 "$here/oracle/bench.py" | tee bench.log
    exit
fi
python3 "$here/oracle/replay.py" | tee replay.log
cat suite.lsrk > legacy.lsrk
python3 "$here/tests/blocks.py" >> legacy.lsrk
"$LASER" test legacy.lsrk --target=native64 --json | tee legacy.log
for target in native64 wasm32; do
    "$LASER" verify core.lsrk --lean --target="$target" --json > "core-$target.json"
    "$LASER" verify math.lsrk --lean --target="$target" --json > "$target.json"
done
build_native
"$LASER" build math.lsrk --target=wasm32 --lean --release -o math.wasm
compile_oracle diff -C link-arg="$O/math.o"
./diff | tee differential.log
node "$here/oracle/wasm.mjs" | tee wasm.log
python3 "$here/oracle/mutate.py" | tee mutations.log
bash "$here/oracle/exhaustive.sh" | tee exhaustive.log
bash "$here/oracle/adapter/run.sh" 2>&1 | tee integrated.log
test "$GM_PIN" = "$(compiler_pin)"
python3 "$here/oracle/evidence.py"

#!/usr/bin/env bash
set -euo pipefail
export POSE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export LASER="$(command -v "$LASER")" LASER_LEAN_CHECK="$(command -v "$LASER_LEAN_CHECK")"
if [[ ${1:-check} != build ]]; then export RUST_TREE="$(cd "${RUST_TREE:?}" && pwd -P)"; fi
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)" LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd -P)"
export TMPDIR="$(mktemp -d "$CARGO_TARGET_DIR/pose.XXXXXXXX")" PYTHONDONTWRITEBYTECODE=1
echo "$TMPDIR"
export CARGO_PROFILE_DEV_DEBUG=0
cd "$POSE"
python3 oracle/project.py | cmp math.lsrk -
python3 oracle/join.py production > "$TMPDIR/pose.lsrk"
cd "$TMPDIR"
compiler_pin() {
    if [[ -n ${K_PIN:-} ]]; then printf '%s\n' "$K_PIN"
    elif [[ -n ${LASER_PIN:-} ]]; then printf '%s\n' "$LASER_PIN"
    elif [[ -n ${KPORT:-} && -f "$KPORT/compiler-pin" ]]; then cat "$KPORT/compiler-pin"
    elif [[ -n ${COMPILER_PIN:-} ]]; then printf '%s\n' "$COMPILER_PIN"
    else git -C "$(dirname "$LASER")" log -1 --format=%H -- :/crates; fi
}
if [[ ${1:-check} == check ]]; then
    compiler_pin > compiler-pin
    grep -Eq '^[0-9a-f]{40}$' compiler-pin || { echo 'Set COMPILER_PIN to the compiler commit' >&2; exit 1; }
    if [[ -n ${KPORT:-} && -f "$KPORT/exact3-pin" ]]; then cat "$KPORT/exact3-pin" > exact3-pin
    elif [[ -n ${EXACT3_PIN:-} ]]; then printf '%s\n' "$EXACT3_PIN" > exact3-pin
    else git -C "$RUST_TREE" rev-parse HEAD > exact3-pin; fi
    (cd "$RUST_TREE/game" && rustc --version) > rustc-version
fi
if [[ ${1:-check} != build ]]; then
    cd "${RUST_TREE:?}/game"
    cargo build --offline --locked -p exact-game-core --message-format=json > "$TMPDIR/cargo.jsonl"
    python3 "$POSE/oracle/libs.py" "$TMPDIR/cargo.jsonl" > "$TMPDIR/dependencies"
    libs=()
    while IFS= read -r lib; do libs+=("$lib"); done < "$TMPDIR/dependencies"
    sed -n '/^fn bits(/,/^}/p; /^fn cases(/,/^}/p' core/tests/fallback_contract.rs > "$TMPDIR/cases.rs"
    cp "$POSE/oracle/roots.rs" "$TMPDIR"
    rustc --edition 2021 "$TMPDIR/roots.rs" --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" "${libs[@]}" -o "$TMPDIR/roots"
    cd "$TMPDIR"
    ./roots > roots.bin
fi
for target in native64 wasm32; do
    "$LASER" verify pose.lsrk --lean --target="$target" --json > "$target.json"
done
"$LASER" build pose.lsrk --target=native64 --release --lean --emit-abi abi --static-lib libpose.a > build.log
"$LASER" build pose.lsrk --target=wasm32 --release --lean -o pose.wasm
case ${1:-check} in
    build) exit 0 ;;
    bench) exec bash "$POSE/oracle/bench.sh" ;;
    check) ;;
    *) echo 'usage: ./check.sh [build|bench]' >&2; exit 2 ;;
esac
(cd "$RUST_TREE/game" && POSE_ABI="$TMPDIR/abi/pose.rs" rustc --edition 2021 -O "$POSE/oracle/codec.rs" \
    --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" "${libs[@]}" \
    -Lnative="$TMPDIR" -lstatic=pose -o "$TMPDIR/codec")
./codec | tee codec.json
adapter_pid=
# The two disposable trees and Cargo targets are disjoint. With the
# two-job toolchain, overlap the suites and keep both results mandatory.
if [[ ${CARGO_BUILD_JOBS:-} == 2 ]]; then
    bash "$POSE/oracle/adapter/check.sh" > adapter.log 2>&1 &
    adapter_pid=$!
    trap 'wait "$adapter_pid" || tail -50 adapter.log' EXIT
fi
bash "$POSE/oracle/harvest.sh"
python3 "$POSE/oracle/replay.py"
"$LASER" build replay.lsrk --lean --release --target=native64 --emit-abi full --static-lib libreplay.a > full.log
(cd "$RUST_TREE/game" && POSE_REPLAY_ABI="$TMPDIR/full/replay.rs" rustc --edition 2021 -O "$POSE/oracle/complete.rs" -Lnative="$TMPDIR" -lstatic=replay -o "$TMPDIR/compare")
./compare | tee complete.log
"$LASER" build replay.lsrk --lean --release --target=wasm32 -o replay.wasm
node "$POSE/oracle/wasm.mjs" | tee wasm.log
python3 "$POSE/oracle/probe.py" | tee probe.log
bash "$POSE/oracle/world.sh"
python3 "$POSE/oracle/mutate.py" | tee mutations.log
if [[ -n ${adapter_pid:-} ]]; then
    trap - EXIT
    if ! wait "$adapter_pid"; then tail -50 adapter.log; exit 1; fi
    cat adapter.log
else
    bash "$POSE/oracle/adapter/check.sh"
fi
cmp compiler-pin <(compiler_pin)
cmp rustc-version <(cd "$TMPDIR/integrated/game" && rustc --version)
python3 "$POSE/oracle/evidence.py"

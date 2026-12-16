#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?set LASER}" "${LASER_LEAN_CHECK:?set LASER_LEAN_CHECK}" "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR}" "${LASER_CACHE_DIR:?set LASER_CACHE_DIR}"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_RELEASE_LTO=false
[[ -d "${HOME:-}/.bun-1.4.5/bin" ]] && export PATH="$HOME/.bun-1.4.5/bin:$PATH"
export LASER="$(realpath "$(command -v "$LASER")")" LASER_LEAN_CHECK="$(realpath "$LASER_LEAN_CHECK")"
mkdir -p "$CARGO_TARGET_DIR/device-audit" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(realpath "$CARGO_TARGET_DIR")" LASER_CACHE_DIR="$(realpath "$LASER_CACHE_DIR")"
export S="$CARGO_TARGET_DIR/device-audit" TMPDIR="$CARGO_TARGET_DIR/device-audit"
if [[ "${1:-}" != build ]]; then
    : "${RUST_TREE:?set RUST_TREE to the Exact3 checkout}"
    export R="$(realpath "$RUST_TREE/gpu/device")" RUSTUP_TOOLCHAIN=1.100.1
    rustc --version | tee "$S/rustc"
    grep -q '^rustc 1\.100\.1 ' "$S/rustc"
fi
cd "$(dirname "$0")"
compiler_commit() {
    # Prefer the actual compiler checkout. Packaged binaries use the
    # revision supplied by the builder.
    git -C "$(dirname "$LASER")" rev-parse HEAD 2>/dev/null || printf '%s\n' "${K_PIN:?set K_PIN}"
}
export K_PIN="$(compiler_commit)"
[[ "$K_PIN" =~ ^[0-9a-f]{40}$ ]]
printf '%s\n' "$K_PIN" >"$S/run-pin"
sha256sum "$LASER" "$LASER_LEAN_CHECK" >"$S/tools.sha256"
cat $(cat sources.order) >"$S/device.lsrk"
python3 oracle/base.py | tee "$S/base.log"
# Recorded kmutate sweeps stand only while their hashes and pin hold.
python3 oracle/sweeps.py | tee "$S/sweeps.log"
bash oracle/check-native.sh
if [[ "${1:-}" == build ]]; then exit 0; fi
EXACT3_PIN="${EXACT3_PIN:-$(git -C "$RUST_TREE" rev-parse HEAD)}"
printf '%s\n' "$EXACT3_PIN" >"$S/exact-pin"
cargo build --manifest-path "$R/Cargo.toml" --locked --offline --release --lib
compile_oracle() {
    rustc --edition=2021 -O "oracle/$1.rs" --extern exact_gpu_device="$CARGO_TARGET_DIR/release/libexact_gpu_device.rlib" -L "$S" -l static=gd -o "$S/$1"
}
if [[ "${1:-}" == bench ]]; then
    compile_oracle bench
    "$(type -P time)" -f 'joint_peak_rss_kib=%M' "$S/bench" 2>&1 | tee "$S/bench.log"
    exit
fi
# The stock suites are the control: a stock failure does not stop the
# check, and evidence.py requires the integrated suites to give the same
# outcome for every test, by name (WORKAROUNDS item 7).
cargo test --no-fail-fast --offline --locked --manifest-path "$R/Cargo.toml" >"$S/stock.log" 2>&1 || true
cargo test --no-fail-fast --offline --locked --manifest-path "$R/../web/fixture/Cargo.toml" >"$S/stock-web.log" 2>&1 || true
grep -E '^test result|^error' "$S/stock.log" "$S/stock-web.log"
python3 oracle/harvest.py >"$S/harvest.log"
cargo build --offline --locked --manifest-path "$R/Cargo.toml" --lib
rustc --edition 2021 -O oracle/vectors.rs --extern exact_gpu_device="$CARGO_TARGET_DIR/debug/libexact_gpu_device.rlib" -o "$S/vectors-bin"
"$S/vectors-bin" | tee "$S/vectors.log"
CARGO_MANIFEST_DIR="$S/file-trace/device" rustc --edition=2024 "$R/src/bin/frames.rs" --extern exact_gpu_device="$CARGO_TARGET_DIR/release/libexact_gpu_device.rlib" -o "$S/stock-frames"
for case in metrics life codec fuzz frames play compact record stress size file_failures; do
    compile_oracle "$case"
    "$S/$case" | tee "$S/$case.log"
done
cmp "$S/refusals.tsv" oracle/refusals.tsv
bash oracle/forced.sh | tee "$S/forced-result"
"$LASER" test "$S/device.lsrk" --target=native64 --pilot-fuel 60000000 | tee "$S/direct.log"
for case in browser session; do
    python3 "oracle/$case.py"
    "$LASER" test "$S/$case.lsrk" --target=native64 --pilot-fuel 60000000 | tee "$S/$case.log"
done
"$LASER" build "$S/device.lsrk" --target=wasm32 --release --lean -o "$S/device.wasm" | tee "$S/wasmbuild"
node oracle/wasm.js | tee "$S/wasm.log"
python3 oracle/arms.py wire
python3 oracle/arms.py validation
pids=()
for i in 0 1; do
    PARTS=2 PART=$i python3 oracle/scenes.py &
    pids+=("$!")
done
for pid in "${pids[@]}"; do wait "$pid"; done
python3 oracle/arms.py large
python3 oracle/mutate.py | tee "$S/mutations.log"
bash oracle/adapter/run.sh >"$S/adapter.log" 2>&1 || true
grep -E '^test result|^error' "$S/adapter.log"
bash oracle/adapter/native.sh
python3 oracle/adapter/bypass.py | tee "$S/bypass.log"
bash shared/check.sh 2>&1 | tee "$S/shared.log"

test "$(compiler_commit)" = "$K_PIN"
sha256sum --check "$S/tools.sha256"
python3 oracle/evidence.py

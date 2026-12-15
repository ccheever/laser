#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?set LASER}" "${LASER_LEAN_CHECK:?set LASER_LEAN_CHECK}" "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR}" "${LASER_CACHE_DIR:?set LASER_CACHE_DIR}"
export PYTHONDONTWRITEBYTECODE=1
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
export K_PIN="${K_PIN:-dc92ac9bdf9c69cb80b57c2959c232341494323a}"
printf '%s\n' "$K_PIN" >"$S/run-pin"
printf '%s\n' "${EXACT3_PIN:-fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f}" >"$S/exact-pin"
cat $(cat sources.order) >"$S/device.lsrk"
bash oracle/check-native.sh
if [[ "${1:-}" == build ]]; then exit 0; fi
cargo build --manifest-path "$R/Cargo.toml" --locked --offline --release --lib
compile_oracle() {
    rustc --edition=2021 -O "oracle/$1.rs" --extern exact_gpu_device="$CARGO_TARGET_DIR/release/libexact_gpu_device.rlib" -L "$S" -l static=gd -o "$S/$1"
}
if [[ "${1:-}" == bench ]]; then
    compile_oracle bench
    "$(type -P time)" -f 'joint_peak_rss_kib=%M' "$S/bench" 2>&1 | tee "$S/bench.log"
    exit
fi
cargo test --offline --locked --manifest-path "$R/Cargo.toml" 2>&1 | tee "$S/stock.log"
python3 oracle/harvest.py >"$S/harvest.log"
cargo build --offline --locked --manifest-path "$R/Cargo.toml" --lib
rustc --edition 2021 -O oracle/vectors.rs --extern exact_gpu_device="$CARGO_TARGET_DIR/debug/libexact_gpu_device.rlib" -o "$S/vectors-bin"
"$S/vectors-bin" | tee "$S/vectors.log"
CARGO_MANIFEST_DIR="$S/file-trace/device" rustc --edition=2024 "$R/src/bin/frames.rs" --extern exact_gpu_device="$CARGO_TARGET_DIR/release/libexact_gpu_device.rlib" -o "$S/stock-frames"
for case in metrics life codec frames play compact record size file_failures; do
    compile_oracle "$case"
    "$S/$case" | tee "$S/$case.log"
done
cp "$S/size.log" "$S/loans"
bash oracle/forced.sh | tee "$S/forced-result"
"$LASER" test "$S/device.lsrk" --target=native64 | tee "$S/direct.log"
for case in browser session; do
    python3 "oracle/$case.py"
    "$LASER" test "$S/$case.lsrk" --target=native64 | tee "$S/$case.log"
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
bash oracle/adapter/run.sh 2>&1 | tee "$S/adapter.log"
bash oracle/adapter/native.sh

python3 oracle/evidence.py

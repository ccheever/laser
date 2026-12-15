set -euo pipefail
cd "$JA_ROOT"
source "$JA_ROOT/oracle/join.sh"
cp oracle/bench.rs "$TMPDIR/"
cd "$RUST_TREE"
cargo build --offline --locked --manifest-path "$TMPDIR/project/Cargo.toml" --release -p exact-js-admit
rustc_bin=rustc
cd "$TMPDIR"
"$LASER" build admit.lsrk --lean --target=native64 --release --emit-abi full >full.log
bash "$JA_ROOT/oracle/adapter/build.sh"
args=(--edition 2021 -C opt-level=3 -C codegen-units=1 -C panic=abort -C lto=thin bench.rs)
"$rustc_bin" "${args[@]}" --extern exact_js_admit="$CARGO_TARGET_DIR/release/libexact_js_admit.rlib" -o stock
"$rustc_bin" "${args[@]}" --extern exact_js_admit=libexact_js_admit.rlib -C link-arg=full.o -o port
python3 "$JA_ROOT/oracle/bench.py"

#!/usr/bin/env bash
set -eu
python3 oracle/adapter/overlay.py integrated
cat > "$S/integrated/manifest/build.rs" <<'RS'
fn main() {
    println!("cargo:rustc-link-search=native={}",env!("S"));
    println!("cargo:rerun-if-changed={}/libgm.a",env!("S"));
}
RS
python3 oracle/skip.py
bridge="$S/integrated/manifest/src/bridge.rs"
cp "$bridge" "$S/bridge.rs"
sed 's@/abi/gm.rs@/skipped.rs@g' "$S/bridge.rs" > "$bridge"
if cargo test --locked --offline --release --manifest-path "$S/integrated/Cargo.toml" --target-dir "$S/integration-build" -p exact-gpu-manifest --lib -- --include-ignored --test-threads=1 > "$S/skip.log" 2>&1; then
    echo "Integration tests passed without K" >&2
    exit 1
fi
grep 'test result: FAILED' "$S/skip.log"
grep -q 'OverflowTrap' "$S/skip.log"
cp "$S/bridge.rs" "$bridge"
cargo test --locked --offline --release --manifest-path "$S/integrated/Cargo.toml" --target-dir "$S/integration-build" -p exact-gpu-manifest -- --include-ignored --nocapture --test-threads=1
cargo test --locked --offline --release --manifest-path "$S/integrated/Cargo.toml" --target-dir "$S/integration-build" -p exact-gpu-bake

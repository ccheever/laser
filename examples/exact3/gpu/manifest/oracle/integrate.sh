#!/usr/bin/env bash
set -euo pipefail
# Exercise the private ABI separately from the public Rust tests. Build
# the unmutated driver too, so a broken runner cannot reject every mutant.
cat "$S/gm.lsrk" tests.lsrk boundaries.lsrk oracle/refusals.lsrk > "$S/bridge_tests.lsrk"
"$LASER" test "$S/bridge_tests.lsrk" 2>&1 | tee "$S/bridge-tests.log"
"$LASER" build "$S/bridge_tests.lsrk" --dev --lean --target=native64 --static-lib "$S/bridge-tests.a" > "$S/bridge-build.log"
read -ra libs < "$S/native-libs"
clang "$S/librunner.a" "$S/bridge-tests.a" "${libs[@]}" -o "$S/runner"
"$S/runner" > "$S/runner.log"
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

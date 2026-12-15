#!/usr/bin/env bash
set -eu
python3 oracle/adapter/overlay.py integrated
cat > "$S/integrated/manifest/build.rs" <<'RS'
fn main() {
    println!("cargo:rustc-link-search=native={}",env!("S"));
    println!("cargo:rerun-if-changed={}/libgm.a",env!("S"));
}
RS
cargo test --locked --offline --release --manifest-path "$S/integrated/Cargo.toml" --target-dir "$S/integration-build" -p exact-gpu-manifest -- --include-ignored --nocapture --test-threads=1
cargo test --locked --offline --release --manifest-path "$S/integrated/Cargo.toml" --target-dir "$S/integration-build" -p exact-gpu-bake

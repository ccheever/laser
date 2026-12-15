set -euo pipefail
cd "$S/integrated-seeded"
cargo test --target-dir "$S/target-seeded" --offline --locked --release -p exact-store-reader --lib hourly_ -- --ignored --test-threads=1

set -euo pipefail
source oracle/adapter/prepare.sh hourly
cargo test --offline --locked --release -p exact-store-faults --test explorer hourly_formatted_log_survives -- --ignored --nocapture --test-threads=1 | tee "$S/hourly-result"

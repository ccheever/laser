source oracle/adapter/prepare.sh integrated
cargo test --offline --locked -p exact-store-faults --test disk -- --test-threads=1
cargo test --offline --locked --release -p exact-store-faults -p exact-store-reader -- --test-threads=2

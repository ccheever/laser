id=sf
source "$common/adapter/workspace.sh" files faults web reader api memory conformance
sed -i '' '/^\[target.*dev-dependencies/,$d' store/conformance/Cargo.toml
sed -n '1,56{ /forbid(unsafe_code)/d; s/, PartialEq//; s/^        false$/        kept_by_default(_file)/; p; }' "$LANE_ROOT/rust/store/files/src/lib.rs" >store/files/src/lib.rs
cat "$dir/oracle/adapter/lib.rs" >>store/files/src/lib.rs
cargo generate-lockfile --offline
cargo test --offline --locked -p exact-store-files -p exact-store-faults --tests
cargo test --offline --locked -p exact-store-web --lib checks::open_law

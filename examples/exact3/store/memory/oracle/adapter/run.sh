id=sm
source "$common/adapter/workspace.sh" api memory conformance sqlite
sed -i '' '/^\[target.*dev-dependencies/,$d' store/sqlite/Cargo.toml
cat "$common/adapter/slices.rs" "$dir/oracle/adapter/lib.rs" >store/memory/src/lib.rs
sed -n '/^#\[cfg(test)\]/,$p' "$LANE_ROOT/rust/store/memory/src/lib.rs" >>store/memory/src/lib.rs
cargo generate-lockfile --offline
cargo test --offline --locked -p exact-store-memory -p exact-store-conformance --tests

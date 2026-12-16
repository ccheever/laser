id=sm
source "$common/adapter/workspace.sh" api memory conformance sqlite
sed '/^\[target.*dev-dependencies/,$d' store/sqlite/Cargo.toml > trimmed.toml
mv trimmed.toml store/sqlite/Cargo.toml
cat "$common/adapter/slices.rs" "$S/backing.rs" "$common/adapter/keys.rs" "$dir/oracle/adapter/lib.rs" >store/memory/src/lib.rs
sed -n '/^#\[cfg(test)\]/,$p' "$RUST_TREE/store/memory/src/lib.rs" >>store/memory/src/lib.rs
mkdir -p store/memory/tests
cp "$dir/oracle/adapter/growth.rs" store/memory/tests/
source "$common/adapter/trace.sh" "$root/store/memory"
python3 "$common/adapter/audit.py" "$root/store/memory/src/lib.rs"
cargo generate-lockfile --offline
cargo test --offline --locked -p exact-store-memory -p exact-store-conformance --tests
if [ "$mode" = bench ]; then source "$dir/oracle/scale.sh"; fi

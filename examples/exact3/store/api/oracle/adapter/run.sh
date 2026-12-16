id=sapi
source "$common/adapter/workspace.sh" api memory
sed -n '6,69p;125p;137,142p;173,180p;201,260{ s/^        false$/        default_durable()/; p; };279,$p' "$RUST_TREE/store/api/src/lib.rs" >store/api/src/lib.rs
cat "$common/adapter/slices.rs" "$S/backing.rs" "$common/adapter/keys.rs" "$common/adapter/lib.rs" >>store/api/src/lib.rs
source "$common/adapter/trace.sh" "$root/store/api"
python3 "$common/adapter/audit.py" "$root/store/api/src/lib.rs"
cargo generate-lockfile --offline
cargo test --offline --locked -p exact-store-api -p exact-store-memory --tests

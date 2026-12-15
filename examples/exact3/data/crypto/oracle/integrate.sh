source /Users/ccheever/k-port/lanes/crypto/lane-env.sh
here="$LANE_ROOT/laser/examples/exact3/data/crypto"
source "$here/oracle/env.sh"
work="$s/crypto-overlay"
if [[ ! -d "$work" ]]; then cp -cR "$LANE_ROOT/rust" "$work"; fi
cd "$work"
cp "$s/abi/crypto.rs" data/crypto/src/k.rs
cat "$here/oracle/adapter/lib.rs" >data/crypto/src/lib.rs
sed -n '/^#\[cfg(test)\]/,$p' "$LANE_ROOT/rust/data/crypto/src/lib.rs" >>data/crypto/src/lib.rs
export RUSTFLAGS="-L native=$s"
export RUST_TEST_THREADS=3
cargo test --offline --locked -p exact-data-crypto -p exact-js-ibex --no-fail-fast

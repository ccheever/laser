source /Users/ccheever/k-port/lanes/crypto/lane-env.sh
here="$LANE_ROOT/laser/examples/exact3/trust"
source "$here/../data/crypto/oracle/env.sh"
work="$s/trust-overlay"
if [[ ! -d "$work" ]]; then cp -cR "$LANE_ROOT/rust" "$work"; fi
cd "$work"
cp "$s/trustabi/trust.rs" trust/src/k.rs
src="$LANE_ROOT/rust/trust/src"
{
  # Reuse the public data declarations, Display and Error plumbing only.
  sed -n '/^pub const ROOT_LIMIT/,/^impl Ed25519Verifier/{ /^impl Ed25519Verifier/!p; }; /^\/\/\/ Freshness policy/,$p' "$src/lib.rs"
  echo
  sed -n '/^#\[derive/,/^fn malformed/{ /^fn malformed/!p; }' "$src/parse.rs"
  sed -n '/^#\[derive/,/^fn check_domain_channel/{ /^fn check_domain_channel/!p; }' "$src/verify.rs"
  sed -n '/let messages =/,/^    \];/ {s/let messages =/const DETAILS: \&[\&str]=\&/;p;}' "$here/oracle/parse.rs"
  sed -n '/^fn pins/,$p' "$here/oracle/packet.rs"
  cat "$here/oracle/adapter/lib.rs"
} >trust/src/lib.rs
export RUSTFLAGS="-L native=$s"
export RUST_TEST_THREADS=3
cargo test --offline --locked -p exact-trust -p exact-delivery --no-fail-fast

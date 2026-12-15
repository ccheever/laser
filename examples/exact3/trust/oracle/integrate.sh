#!/bin/sh
# Runs the crate's unmodified tests and a dependent's tests over the adapter,
# then compares the adapter with the unmodified crate through the public
# interface.
here=$(cd "$(dirname "$0")/.." && pwd -P)
shared="$here/../data/crypto/oracle"
CHECK_CRATE=trust
export CHECK_CRATE
. "$shared/env.sh"
work="$s/overlay"
rm -rf "$work"
mkdir -p "$work"
(cd "$RUST_TREE" && tar cf - --exclude ./target --exclude ./.git --exclude node_modules .) | (cd "$work" && tar xf -)
cd "$work"
cp "$s/trustabi/trust.rs" trust/src/k.rs
src="$RUST_TREE/trust/src"
{
  # The public data declarations with their Display and Error impls.
  sed -n '/^pub const ROOT_LIMIT/,/^impl Ed25519Verifier/{ /^impl Ed25519Verifier/!p; }; /^\/\/\/ Freshness policy/,$p' "$src/lib.rs"
  echo
  sed -n '/^#\[derive/,/^fn malformed/{ /^fn malformed/!p; }' "$src/parse.rs"
  sed -n '/^#\[derive/,/^fn check_domain_channel/{ /^fn check_domain_channel/!p; }' "$src/verify.rs"
  sed -n '/let messages =/,/^    \];/ {s/let messages =/const DETAILS: \&[\&str]=\&/;p;}' "$here/oracle/parse.rs"
  sed -n '/^fn pins/,$p' "$here/oracle/packet.rs"
  cat "$here/oracle/adapter/lib.rs"
} >trust/src/lib.rs
RUSTFLAGS="-L native=$s"
RUST_TEST_THREADS=3
export RUSTFLAGS RUST_TEST_THREADS
cargo test --offline --locked -p exact-trust -p exact-delivery --no-fail-fast
sh "$here/oracle/public.sh"
sh "$here/oracle/skipk.sh"

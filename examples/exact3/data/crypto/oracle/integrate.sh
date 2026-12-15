#!/bin/sh
# Runs the crate's unmodified tests and a dependent's tests over the adapter.
here=$(cd "$(dirname "$0")/.." && pwd -P)
shared="$here/oracle"
CHECK_CRATE=crypto
export CHECK_CRATE
. "$shared/env.sh"
work="$s/overlay"
rm -rf "$work"
mkdir -p "$work"
(cd "$RUST_TREE" && tar cf - --exclude ./target --exclude ./.git --exclude node_modules .) | (cd "$work" && tar xf -)
cd "$work"
cp "$s/abi/crypto.rs" data/crypto/src/k.rs
cat "$here/oracle/adapter/lib.rs" >data/crypto/src/lib.rs
sed -n '/^#\[cfg(test)\]/,$p' "$RUST_TREE/data/crypto/src/lib.rs" >>data/crypto/src/lib.rs
RUSTFLAGS="-L native=$s"
RUST_TEST_THREADS=3
export RUSTFLAGS RUST_TEST_THREADS
cargo test --offline --locked -p exact-data-crypto -p exact-js-ibex --no-fail-fast
# The same public rows from the unmodified crate and from the adapter.
for side in ref overlay; do
  cp "$here/oracle/public.rs" "$s/$side/data/crypto/tests/k_public.rs" 2>/dev/null || {
    mkdir -p "$s/$side/data/crypto/tests"
    cp "$here/oracle/public.rs" "$s/$side/data/crypto/tests/k_public.rs"
  }
  if ! (cd "$s/$side" && PUBLIC_OUT="$s/$side.rows" cargo test --release --offline --locked -p exact-data-crypto --test k_public >"$s/$side.public.log" 2>&1); then cat "$s/$side.public.log"; rm -f "$s/$side/data/crypto/tests/k_public.rs"; exit 1; fi
  rm "$s/$side/data/crypto/tests/k_public.rs"
done
cmp "$s/ref.rows" "$s/overlay.rows"
echo "$(wc -l <"$s/ref.rows" | tr -d ' ') public rows compared, among them a fill of 2^32+77 bytes and digests of up to as many"
sh "$here/oracle/skipk.sh"

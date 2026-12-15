#!/bin/sh
# Compiles the public-interface probes and the generated metadata sets against
# the unmodified crate and against the adapter, and compares every result,
# every panic message and the order of verifier calls.
here=$(cd "$(dirname "$0")/.." && pwd -P)
shared="$here/../data/crypto/oracle"
CHECK_CRATE=trust
export CHECK_CRATE
. "$shared/env.sh"
RUSTFLAGS="-L native=$s"
export RUSTFLAGS
for side in ref overlay; do
  (
    cd "$s/$side"
    sed '/^#\[test\]/,$d' "$RUST_TREE/trust/tests/explorer.rs" >trust/tests/k_public.rs
    cp trust/tests/k_public.rs trust/tests/k_many.rs
    cat "$here/oracle/cases.rs" "$here/oracle/public.rs" >>trust/tests/k_public.rs
    cat "$here/oracle/many.rs" >>trust/tests/k_many.rs
    lock=--locked
    # The probes run with overflow checks, as `cargo test` builds them.
    PUBLIC_OUT="$s/$side.out" cargo test --offline $lock -p exact-trust --test k_public -- --nocapture >"$s/$side.calls" 2>&1
    MANY_OUT="$s/$side.many" MANY_SETS="${EXACT3_MANY_SETS:-1000000}" cargo test --release --offline $lock -p exact-trust --test k_many >"$s/$side.many.log" 2>&1
    rm trust/tests/k_public.rs trust/tests/k_many.rs
  )
  grep '^callback ' "$s/$side.calls" >"$s/$side.trace"
done
cmp "$s/ref.out" "$s/overlay.out"
cmp "$s/ref.trace" "$s/overlay.trace"
cmp "$s/ref.many" "$s/overlay.many"
echo "$(($(wc -l <"$s/ref.out") - 1)) public state comparisons passed, $(grep -c ' PANIC ' "$s/ref.out" || true) of them panics with equal messages"
tail -2 "$s/ref.many"

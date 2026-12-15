#!/usr/bin/env bash
# Run exact-core's release sizes check (tests/release_observation) on the
# unmodified tree, then compare the sizes it prints with the adapter's run in
# $BRIDGE/exact-core-release.log. Equal sizes pass, whatever the ceilings say;
# the results go to $BRIDGE/exact-core-release.sizes.
set -euo pipefail
stock="$BRIDGE/release-stock"
rm -rf "$stock"
cp -a "$RUST_TREE" "$stock"
(
    cd "$stock"
    unset RUSTC RUSTDOCFLAGS LLVM_PROFILE_FILE
    CARGO_TARGET_DIR="$TMPDIR/release-stock-target" cargo "$@"
) > "$BRIDGE/exact-core-release.stock.log" 2>&1 || true
rm -rf "$stock"
sizes() { grep -m1 '^\[("CoreSession", ' "$1"; }
adapter="$(sizes "$BRIDGE/exact-core-release.log")"
unmodified="$(sizes "$BRIDGE/exact-core-release.stock.log")"
printf 'adapter %s\nunmodified %s\n' "$adapter" "$unmodified" > "$BRIDGE/exact-core-release.sizes"
if [[ -z $adapter || $adapter != "$unmodified" ]]; then
    cat "$BRIDGE/exact-core-release.sizes" >&2
    exit 1
fi

#!/bin/sh
# Builds the unmodified crates from RUST_TREE in a small workspace beside the
# harness packages and runs the crates' own tests.
shared=$(dirname "$0")
. "$shared/env.sh"
rm -rf "$s/ref"
mkdir -p "$s/ref/trust" "$s/ref/data/crypto"
cd "$s/ref"
cp -R "$RUST_TREE/trust/." trust/
cp -R "$RUST_TREE/data/crypto/." data/crypto/
python3 "$shared/workspace.py" "$RUST_TREE"
# Drops the workspace packages this check does not build. Nothing may enter
# the lock that the reference does not pin.
if ! cargo tree --offline >"$s/tree.log" 2>&1; then
  cargo fetch --manifest-path "$RUST_TREE/Cargo.toml" --locked
  cargo tree --offline >"$s/tree.log"
fi
python3 - "$RUST_TREE/Cargo.lock" <<'PY'
import re, sys
def pins(f):
    return {p for p in re.findall(r'name = "([^"]+)"\nversion = "(.*?)"(?:\nsource = "(.*?)"\nchecksum = "(.*?)")?', open(f).read()) if p[2]}
assert pins('Cargo.lock') <= pins(sys.argv[1])
PY
rustc --version
cargo test --release --offline --locked -p exact-trust -p exact-data-crypto

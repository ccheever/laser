#!/bin/bash
# linked.rs uses env!("CARGO") to launch nested cargo rustc calls.
# Preserve the test source and keep these invocations locked and offline.
set -euo pipefail
export CT_ABI=$d CARGO_NET_OFFLINE=true
export CT_CARGO=$(command -v cargo)
cat >"$d/bin/cargo-product" <<'SH'
#!/bin/bash
set -e
cmd=$1
shift
exec "$CT_CARGO" "$cmd" --offline --locked "$@"
SH
cat >"$d/bin/product-rustc" <<'SH'
#!/bin/bash
export CARGO="$CT_ABI/bin/cargo-product"
exec "$@"
SH
chmod +x "$d/bin/"{cargo-product,product-rustc}
cd "$d/tree"
RUSTC_WRAPPER="$d/bin/product-rustc" cargo test --offline --locked --release -p exact-text-coretext --test linked -- --ignored --nocapture

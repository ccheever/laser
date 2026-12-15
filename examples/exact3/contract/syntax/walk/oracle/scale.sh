#!/usr/bin/env bash
# Time reversed-key map rebuilds, stock Rust against the K adapter, both
# release builds. Pass the run directory a full ./check.sh printed.
set -euo pipefail
group=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
here=$(cd "$1" && pwd)
: "${RUST_TREE:?}"
cd "$here"
rm -rf stock-scale
python3 - "$RUST_TREE" stock-scale <<'PY'
import shutil, sys
shutil.copytree(sys.argv[1], sys.argv[2], symlinks=True, ignore=shutil.ignore_patterns('.git', 'target'))
PY
for tree in stock-scale work; do
  mkdir -p "$tree/contract/syntax/examples"
  cp "$group/oracle/scale.rs" "$tree/contract/syntax/examples/walk_scale.rs"
done
flags=$'-L\x1f'"dependency=$here/stock-scale"
# Separate target directories: the two builds share crate and example
# names and would otherwise overwrite each other's executables.
(cd stock-scale && CARGO_TARGET_DIR="$here/scale-stock" CARGO_ENCODED_RUSTFLAGS="$flags" cargo build --offline --locked --release -p contract-syntax --example walk_scale --message-format=json) >stock-scale.json
flags=$'-L\x1f'"dependency=$here"$'\x1f--extern\x1f'"walk_ffi=$here/libwalk_ffi.rlib"
(cd work && CARGO_TARGET_DIR="$here/scale-k" CARGO_ENCODED_RUSTFLAGS="$flags" cargo build --offline --locked --release -p contract-syntax --example walk_scale --message-format=json) >k-scale.json
exe() { python3 -c 'import json,sys
print([a["executable"] for a in map(json.loads, open(sys.argv[1])) if a.get("executable") and a["target"]["name"]=="walk_scale"][0])' "$1"; }
stock=$(exe stock-scale.json)
ported=$(exe k-scale.json)
[[ $stock != "$ported" ]]
for round in 1 2 3; do
  echo "stock round $round"; "$stock"
  echo "K adapter round $round"; "$ported"
done

#!/usr/bin/env bash
set -euo pipefail
s="$EA_BUILD"
export TMPDIR="$s"
bash oracle/build.sh replay
(cd "$RUST_TREE" && cargo build --message-format=json --offline --locked --release -p exact-engine-api -p exact-collection-door -p exact-image-api) > "$s/check.artifacts"
clang -O3 -ffp-contract=off -c "$s/abi/api.c" -o "$s/api.o"
export BINDINGS="$s/abi/api.rs"
python3 oracle/link.py check.artifacts main compare exact_engine_api
"$s/compare"

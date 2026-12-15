#!/bin/bash
set -euo pipefail
cp "$src/oracle/scalars.rs" .
cp "$RUST_TREE/text/coretext/src/"{fonts,shaper}.rs .
mkdir -p shaper
cp "$RUST_TREE/text/coretext/src/shaper/word_cache.rs" shaper/
cat "$src/oracle/observe.rs" >>shaper.rs
python3 "$src/oracle/link.py" scalars.rs scalars
./scalars | tee scalars.log

#!/bin/bash
set -euo pipefail
cp "$src/oracle/scalars.rs" .
cp "$RUST_TREE/text/coretext/src/"{fonts,shaper,typesetter}.rs .
mkdir -p shaper
cp "$RUST_TREE/text/coretext/src/shaper/word_cache.rs" shaper/
cat "$src/oracle/observe.rs" >>shaper.rs
cat "$src/oracle/observe_fonts.rs" >>fonts.rs
sed -n "/^fn style_row/,/^}/p" "$src/oracle/adapter/wrap.rs" >>typesetter.rs
cat "$src/oracle/observe_typesetter.rs" >>typesetter.rs
cat "$src/oracle/floats.rs" >>typesetter.rs
python3 "$src/oracle/link.py" scalars.rs scalars
./scalars | tee scalars.log

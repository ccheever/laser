#!/bin/bash
set -eu
source "$LANE_ROOT/lane-env.sh"
d="$LANE_ROOT/scratch"
python3 oracle/reference.py integrated
cp oracle/adapter/tables.rs "$d/native/"
rustc --edition=2021 -O -Clink-arg="$d/native/color.o" "$d/native/tables.rs" -o "$d/tables"
"$d/tables" > "$d/integrated/color/src/tables.rs"
cmp "$d/integrated/color/src/tests.rs" "$LANE_ROOT/rust/color/src/tests.rs"
diff -qr "$d/integrated/motion" "$LANE_ROOT/rust/motion"

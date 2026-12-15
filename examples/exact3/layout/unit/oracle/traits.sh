set -euo pipefail
d="$OUT_DIR"
rustc --edition 2021 -O --crate-name adapter --crate-type rlib "$d/integration/adapter/lib.rs" \
    --extern laser_unit="$d/liblaser_unit.rlib" -o "$d/libadapter.rlib"
rustc --edition 2021 -O --test oracle/traits.rs -L dependency="$d" \
    --extern reference="$CARGO_TARGET_DIR/release/libexact_layout_unit.rlib" \
    --extern adapter="$d/libadapter.rlib" -C link-arg="$d/lib.o" -o "$d/traits"
"$d/traits" | tee "$d/traits.log"

set -euo pipefail
python3 oracle/fixtures.py
cp oracle/harvest.rs "$d/"
cd "$RUST_TREE"
rustc --edition 2021 -Clto=thin -Ccodegen-units=1 -Cpanic=abort -O "$d/harvest.rs" \
    --extern exact_num="$d/stock-target/release/libexact_num.rlib" -o "$d/harvest"
cd "$d"
"$d/harvest"

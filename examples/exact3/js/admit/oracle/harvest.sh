set -euo pipefail
cd "$JA_ROOT"
python3 oracle/cases.py
cp oracle/harvest.rs "$TMPDIR/"
cp "$RUST_TREE/js/admit/tests/matrix.rs" "$TMPDIR/"
cd "$TMPDIR"
rustc --test --edition=2021 harvest.rs --extern stock="$CARGO_TARGET_DIR/debug/libexact_js_admit.rlib" -o harvest
for group in boundaries random matrix audit; do
  : >vectors.bin
  ./harvest --test-threads=1 "$group"
  mv vectors.bin "$group.bin"
done
cat boundaries.bin random.bin matrix.bin audit.bin >vectors.bin

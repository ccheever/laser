set -euo pipefail
mkdir -p "$TMPDIR/providers"
cd "$TMPDIR/providers"
cp "$VIEWS"/../shared/*.lsrk .
for op in shape rigslot_provider anchorkey_provider; do
    python3 "$VIEWS/../oracle/base/$op.py" "$VIEWS/.."
done
for name in rigslot anchorkey pieces overlayroot scopeloans; do
    "$LASER" test "${name}_test.lsrk" --target=native64 | tee "$name.tests"
    "$LASER" build "${name}_test.lsrk" --release --lean --target=wasm32 -o "$name.wasm"
    node "$VIEWS/../shared/wasm.mjs" "$name" | tee "$name.run"
done

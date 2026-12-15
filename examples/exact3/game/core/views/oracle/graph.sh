set -euo pipefail
mkdir -p "$TMPDIR/layers"
cd "$TMPDIR/layers"
for src in look_buffer boxes equality declaration; do
    cp "$VIEWS/../shared/$src.lsrk" "$src.lsrk"
done
for name in "$@"; do
    cat "$VIEWS/$name.lsrk" "$VIEWS/oracle/${name}_test.lsrk" > "${name}_test.lsrk"
    "$LASER" test "${name}_test.lsrk" --target=native64 | tee "$name.tests"
    "$LASER" build "${name}_test.lsrk" --release --lean --target=wasm32 -o "$name.wasm" | tee "$name.build"
    node "$VIEWS/../shared/wasm.mjs" "$name" | tee "$name.run"
done

set -euo pipefail
mkdir -p "$TMPDIR/layers"
cd "$TMPDIR/layers"
for src in look_buffer boxes equality declaration typed payload instance arguments calls presentation proof held; do
    cp "$VIEWS/../shared/$src.lsrk" "$src.lsrk"
done
python3 "$VIEWS/../oracle/base/shape.py" "$VIEWS/.."
for name in "$@"; do
    cat "$VIEWS/$name.lsrk" > "${name}_test.lsrk"
    if [[ $name == layer ]]; then python3 "$VIEWS/oracle/layer_faults.py" "$VIEWS/layer.lsrk" >> layer_test.lsrk; fi
    cat "$VIEWS/oracle/${name}_test.lsrk" >> "${name}_test.lsrk"
    if [[ $name == snapshot ]]; then python3 "$VIEWS/oracle/snapshot_faults.py" "$VIEWS/snapshot.lsrk" >> snapshot_test.lsrk; fi
    if [[ $name == scene ]]; then python3 "$VIEWS/oracle/scene_faults.py" "$VIEWS/scene.lsrk" >> scene_test.lsrk; fi
    if [[ $name == directory ]]; then python3 "$VIEWS/oracle/directory_faults.py" "$VIEWS/directory.lsrk" >> directory_test.lsrk; fi
    "$LASER" test "${name}_test.lsrk" --target=native64 | tee "$name.tests"
    "$LASER" build "${name}_test.lsrk" --release --lean --target=wasm32 -o "$name.wasm" | tee "$name.build"
    node "$VIEWS/../shared/wasm.mjs" "$name" | tee "$name.run"
done

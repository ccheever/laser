set -euo pipefail
mkdir -p "$TMPDIR/layers"
cd "$TMPDIR/layers"
for src in look_buffer boxes equality declaration typed payload instance arguments calls presentation proof scopeloans held breaks owner simread change overlayroot; do
    cp "$VIEWS/../shared/$src.lsrk" "$src.lsrk"
done
python3 "$VIEWS/../oracle/base/shape.py" "$VIEWS/.."
python3 "$VIEWS/../oracle/base/breaks_provider.py" "$VIEWS/.."
for name in "$@"; do
    cat "$VIEWS/$name.lsrk" > "${name}_test.lsrk"
    if [[ $name == layer ]]; then python3 "$VIEWS/oracle/layer_faults.py" "$VIEWS/layer.lsrk" >> layer_test.lsrk; fi
    cat "$VIEWS/oracle/${name}_test.lsrk" >> "${name}_test.lsrk"
    if [[ $name == snapshot ]]; then python3 "$VIEWS/oracle/snapshot_faults.py" "$VIEWS/snapshot.lsrk" >> snapshot_test.lsrk; fi
    if [[ $name == scene ]]; then python3 "$VIEWS/oracle/scene_faults.py" "$VIEWS/scene.lsrk" >> scene_test.lsrk; fi
    if [[ $name == directory ]]; then python3 "$VIEWS/oracle/directory_faults.py" "$VIEWS/directory.lsrk" >> directory_test.lsrk; fi
    if [[ $name == pending ]]; then python3 "$VIEWS/oracle/pending_faults.py" "$VIEWS/pending.lsrk" >> pending_test.lsrk; fi
    # Reserve shared/wasm.mjs's "pending" for InputEvent traces.
    entry="$name"
    if [[ $name == pending ]]; then
        entry=views_pending
        mv pending_test.lsrk views_pending_test.lsrk
    fi
    "$LASER" test "${entry}_test.lsrk" --target=native64 | tee "$name.tests"
    "$LASER" build "${entry}_test.lsrk" --release --lean --target=wasm32 -o "$entry.wasm" | tee "$name.build"
    node "$VIEWS/../shared/wasm.mjs" "$entry" | tee "$name.run"
done

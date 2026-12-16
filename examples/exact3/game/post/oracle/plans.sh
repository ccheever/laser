set -euo pipefail
for kind in stock overlay; do
    src="$RUST_TREE/game/post/src"
    libs=(-L "$W")
    setter='if p!=0 {scene.scales.set(7,p);}'
    if [[ $kind == overlay ]]; then
        src="$W/tree/game/post/src"
        setter='assert!(scene.native.0.set_scale(0,7,p.into()).unwrap());'
        libs=(-L "$W" -lstatic=gp -lstatic=stage -lstatic=store)
    fi
    dir="$W/observe-$kind"
    mkdir -p "$dir"
    cp -R "$src/." "$dir/"
    printf '\npub(crate) fn set_fixture(scene:&mut ScaledScene,p:u8){%s}\n' "$setter" >>"$dir/scale.rs"
    python3 oracle/typed.py "$kind" >>"$dir/lib.rs"
    cat oracle/panic.rs oracle/plans.rs >>"$dir/lib.rs"
    rustc -C debug-assertions=no --edition 2021 --crate-name exact_game_post "@$W/args" "${libs[@]}" "$dir/lib.rs" -o "$dir/plans"
    "$dir/plans" >"$W/$kind.plans" 2>"$W/$kind.typed"
done
cmp "$W/stock.typed" "$W/overlay.typed"
cmp "$W/stock.plans" "$W/overlay.plans"
cmp oracle/plans.txt "$W/stock.plans"
cat schedule.lsrk scale.lsrk >"$W/plans.lsrk"
python3 oracle/plans.py >>"$W/plans.lsrk"
"$LASER" test "$W/plans.lsrk" --json >"$W/plans.json"
sed -e 's/count==0 or skip/count==1 or skip/' -e 's/if scaled and index==1/if scaled and index==2/' "$W/plans.lsrk" >"$W/fault-plans.lsrk"
if "$LASER" test "$W/fault-plans.lsrk" --json >"$W/fault-plans.json"; then exit 1; fi
node oracle/wasm-frame.mjs "$W" | tee "$W/wasm-frame.json"

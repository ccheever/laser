#!/bin/bash
set -euo pipefail
out=${1:?output directory}
shift
g=$GC_ROOT
cd "$g"
mapfile -t parts < base/join
cat "${parts[@]}" oracle/base/growth.lsrk > "$out/gc.lsrk"

build_native() {
    cd "$out"
    "$LASER" build gc.lsrk --lean --release --target=native64 \
        --emit-abi abi --static-lib libgc.a > build.log
    head -3 build.log
    cd "$RUST_TREE/game"
    mapfile -t libs < "$out/libs"
    GC_ABI="$out/abi/gc.rs" rustc --edition 2021 -O -C overflow-checks=yes \
        -C codegen-units=1 --cfg with_k \
        --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
        "${libs[@]}" -Lnative="$out" -lstatic=gc "$g/oracle/base/reference.rs" -o "$out/oracle"
    cd "$out"
}

case ${1:-check} in
    bench)
        bash "$g/oracle/base/record.sh" "$out" bench
        build_native
        python3 "$g/oracle/base/measure.py" roll
        cat roll.csv
        exit 0 ;;
    check) ;;
    *) echo "usage: ./check.sh [bench]" >&2; exit 2 ;;
esac

bash oracle/base/harvest.sh "$out"
bash oracle/base/record.sh "$out"
bash oracle/base/arguments.sh "$out"
bash oracle/base/payload.sh "$out"
bash oracle/base/declaration.sh "$out"
bash oracle/base/calls.sh "$out"
bash oracle/base/registration.sh "$out"
bash oracle/base/rebuild.sh "$out"
bash oracle/base/presentation.sh "$out"
bash oracle/base/pending.sh "$out"
bash oracle/base/argwire.sh "$out"
bash oracle/base/typed.sh "$out"
bash oracle/base/instance.sh "$out"
bash oracle/base/capability.sh "$out"
bash oracle/base/capwire.sh "$out"
bash oracle/base/columnkind.sh "$out"
bash oracle/base/parsed.sh "$out"
bash oracle/base/held.sh "$out"
bash oracle/base/maker.sh "$out"
bash oracle/base/anchors.sh "$out"
bash oracle/base/actions.sh "$out"
bash oracle/base/mail.sh "$out"
bash oracle/base/breaks.sh "$out"
bash oracle/base/runindex.sh "$out"
bash oracle/base/wake.sh "$out"
bash oracle/base/rigslot.sh "$out"
bash oracle/base/enginework.sh "$out"
bash oracle/base/activity.sh "$out"
bash oracle/base/stepbind.sh "$out"
bash oracle/base/pubvalue.sh "$out"
bash oracle/base/spatial.sh "$out"
bash oracle/base/gamecatalog.sh "$out"
bash oracle/base/resbind.sh "$out"
bash oracle/base/resourceedit.sh "$out"
bash oracle/base/worldbatch.sh "$out"
bash oracle/base/stagebatch.sh "$out"
bash oracle/base/adopted.sh "$out"
bash oracle/base/derive.sh "$out"
bash oracle/base/scratchrun.sh "$out"
bash oracle/base/payloadread.sh "$out"
bash oracle/base/lookdecode.sh "$out"
bash oracle/base/scratchslot.sh "$out"
bash oracle/base/gameterms.sh "$out"
bash oracle/base/scopeloans.sh "$out"
bash oracle/base/depusers.sh "$out"
bash oracle/base/sections.sh "$out"
bash oracle/base/describe.sh "$out"
bash oracle/base/scopetable.sh "$out"
bash oracle/base/ordkeys.sh "$out"
bash oracle/base/tickets.sh "$out"
bash oracle/base/blockbind.sh "$out"
bash oracle/base/pubshape.sh "$out"
bash oracle/base/anchorkey.sh "$out"
bash oracle/base/track.sh "$out"
bash oracle/base/identity.sh "$out"
bash oracle/base/listing.sh "$out"
bash oracle/base/rowread.sh "$out"
bash oracle/base/summary.sh "$out"
bash oracle/base/initialised.sh "$out"
bash oracle/base/loadcontent.sh "$out"
bash oracle/base/factory.sh "$out"
bash oracle/base/pieces.sh "$out"
bash oracle/base/loanq.sh "$out"
bash oracle/base/bake.sh "$out"
bash oracle/base/pagehash.sh "$out"
bash oracle/base/markcache.sh "$out"
bash oracle/base/capture.sh "$out"
bash oracle/base/prepare.sh "$out"
bash oracle/base/paths.sh "$out"
bash oracle/base/roots.sh "$out"
bash oracle/base/overlayroot.sh "$out"
bash oracle/base/recording.sh "$out"
bash oracle/base/resourceinfo.sh "$out"
bash oracle/base/loadhook.sh "$out"
bash oracle/base/resourcewire.sh "$out"
bash oracle/base/seal.sh "$out"
bash oracle/base/projection.sh "$out"
bash oracle/base/lerp.sh "$out"
bash oracle/base/until.sh "$out"
bash oracle/base/owner.sh "$out"
bash oracle/base/simread.sh "$out"
bash oracle/base/camera.sh "$out"
bash oracle/base/boundary.sh "$out"
bash oracle/base/proof.sh "$out"
bash oracle/base/change.sh "$out"
bash oracle/base/data.sh "$out"
bash oracle/base/compare.sh "$out"
cat "$out/gc.lsrk" base/{roll_at,shared_tests,chance_tests,section_tests,data_text_tests}.lsrk \
    "$g/../data/tests/"{text,km_text}.lsrk \
    oracle/base/blocks.lsrk > "$out/tests.lsrk"
cd "$out"
python3 "$g/oracle/base/replay.py" | tee replay.log
python3 "$g/oracle/base/small.py"
"$LASER" test tests.lsrk --target=native64 | tee tests.log
python3 "$g/oracle/base/sweep.py" | tee mutations.log
for target in native64 wasm32; do
    "$LASER" verify gc.lsrk --lean --target="$target" --json > "$target.json"
done
"$LASER" verify tests.lsrk --lean --target=native64 --json > tests.json
build_native
./oracle > native.txt
cmp reference.txt native.txt
bash "$g/oracle/base/generated.sh" "$out"
bash "$g/oracle/adapter/test.sh" "$out"
"$LASER" build gc.lsrk --lean --release --target=wasm32 -o gc.wasm
node "$g/oracle/base/wasm.mjs" | tee wasm.log

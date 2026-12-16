#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
mkdir "$out/shared"
cd "$out/shared"
cp "$here/"*.lsrk .
cp "$here/../motion/sampling.lsrk" .
python3 "$here/../oracle/base/shape.py" "$here/.."
python3 "$here/../oracle/base/wire_provider.py" "$here/.."
python3 "$here/../oracle/base/save_provider.py" "$here/.."
python3 "$here/../oracle/base/recording_provider.py" "$here/.."
python3 "$here/../oracle/base/loadhook_provider.py" "$here/.."
python3 "$here/../oracle/base/seal_provider.py" "$here/.."
python3 "$here/../oracle/base/resbind_provider.py" "$here/.."
python3 "$here/../oracle/base/resourceedit_provider.py" "$here/.."
python3 "$here/../oracle/base/worldbatch_provider.py" "$here/.."
python3 "$here/../oracle/base/stagebatch_provider.py" "$here/.."
python3 "$here/../oracle/base/adopted_provider.py" "$here/.."
python3 "$here/../oracle/base/scratchrun_provider.py" "$here/.."
python3 "$here/../oracle/base/scratchslot_provider.py" "$here/.."
python3 "$here/../oracle/base/describe_provider.py" "$here/.."
python3 "$here/../oracle/base/tickets_provider.py" "$here/.."
python3 "$here/../oracle/base/blockbind_provider.py" "$here/.."
python3 "$here/../oracle/base/pubshape_provider.py" "$here/.."
python3 "$here/../oracle/base/anchorkey_provider.py" "$here/.."
python3 "$here/../oracle/base/track_provider.py" "$here/.."
python3 "$here/../oracle/base/identity_provider.py" "$here/.."
python3 "$here/../oracle/base/listing_provider.py" "$here/.."
python3 "$here/../oracle/base/summary_provider.py" "$here/.."
python3 "$here/../oracle/base/loadcontent_provider.py" "$here/.."
python3 "$here/../oracle/base/bake_provider.py" "$here/.."
python3 "$here/../oracle/base/pagehash_provider.py" "$here/.."
python3 "$here/../oracle/base/capture_provider.py" "$here/.."
python3 "$here/../oracle/base/paths_provider.py" "$here/.."
python3 "$here/../oracle/base/roots_provider.py" "$here/.."
python3 "$here/../oracle/base/rigslot_provider.py" "$here/.."
python3 "$here/../oracle/base/wake_provider.py" "$here/.."
python3 "$here/../oracle/base/breaks_provider.py" "$here/.."
python3 "$here/../oracle/base/mail_provider.py" "$here/.."
python3 "$here/../oracle/base/anchors_provider.py" "$here/.."
python3 "$here/../oracle/base/maker_provider.py" "$here/.."
python3 "$here/../oracle/base/projection_provider.py" "$here/.."
python3 "$here/../oracle/shared_sweep.py" "$out"
for driver in *_test.lsrk; do
    name=${driver%_test.lsrk}
    timeout=()
    if [[ $name == runindex ]]; then timeout=(--native-timeout-ms 3600000); fi
    if ! "$LASER" test "$driver" --target=native64 "${timeout[@]}" --json > "$name.tests.json"; then
        cat "$name.tests.json" >&2
        exit 1
    fi
    python3 "$here/../oracle/base/test_report.py" "$driver" "$name.tests.json"
    "$LASER" build "$driver" --release --lean --target=native64 \
        --emit-abi "$name-abi" --static-lib "lib$name.a" | tee "$name.native"
    "$LASER" build "$driver" --release --lean --target=wasm32 -o "$name.wasm" | tee "$name.build"
    node "$here/wasm.mjs" "$name" | tee "$name.run"
done

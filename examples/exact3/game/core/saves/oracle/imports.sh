#!/bin/bash
# Keep standalone imports separate from the lead's aggregate join. Both
# Game Data siblings come from the production K sources.
set -euo pipefail
out=$1
core=$(cd .. && pwd -P)
cp ../shared/{page_layout,columnkind,registration,rebuild,capability,boundary,capwire,kind,versions,detached,slot,records,shapes,values,diagnostics,argwire,pending}.lsrk "$out/"
for driver in active scalar directories fragments transforms graphs columns hooks; do
    dest="$out/${driver}_test.lsrk"
    cat "oracle/${driver}_imports.lsrk" > "$dest"
    if [[ $driver == directories ]]; then
        (cd "$core"; xargs cat < base/join; xargs cat < base/data.join; cd events; xargs cat < join) >> "$dest"
    fi
    cat "$driver.lsrk" "oracle/${driver}_tests.lsrk" >> "$dest"
done
cd "$out"
python3 "$core/oracle/base/shape.py" "$core"
python3 "$core/oracle/base/wire_provider.py" "$core"
for driver in active scalar directories fragments transforms graphs columns hooks; do
    "$LASER" test "${driver}_test.lsrk" --target=native64 | tee "$driver.test"
    "$LASER" build "${driver}_test.lsrk" --release --lean --target=wasm32 -o "$driver.wasm" > "$driver.build"
    node "$core/shared/wasm.mjs" "$driver" | tee "$driver.run"
done

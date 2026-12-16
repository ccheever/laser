#!/bin/bash
set -euo pipefail
out=${1:?World work directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
bash "$here/record.sh" "$out"
cd "$out/ordinary"
sha256sum -c "$here/shown.sha256"
python3 "$here/vectors.py"
"$LASER" test ordinary_tests.lsrk --target=native64 | tee tests.log
"$LASER" build driver.lsrk --lean --release --target=wasm32 -o driver.wasm
"$LASER" build driver.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libdriver.a > native.log
cp "$here/native.rs" .
d=$PWD
(
    cd "$RUST_TREE/game"
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 "$d/native.rs" -Lnative="$d" -lstatic=driver -o "$d/run"
)
./run | tee native-replay.log
for fault in skip replace; do
    if GC_SHOWN_CONTROL="$fault" ./run > "$fault-control.log" 2>&1; then
        echo "accepted Shown $fault control" >&2
        exit 1
    fi
    grep -q 'Shown publication' "$fault-control.log"
    echo "refused Shown $fault"
done
node "$here/wasm.mjs" | tee wasm.log
python3 "$here/../sweep.py" "$here/mutate.py" -- driver.lsrk shown-*.bin ../dense/dense.txt ../dense/dense-*.bin ../interrupt/*.bin "$here/wasm.mjs" "$here/check.sh" | tee mutations.log

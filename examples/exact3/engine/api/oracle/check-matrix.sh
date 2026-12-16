#!/usr/bin/env bash
set -euo pipefail
s="$EA_BUILD"
if [[ ${1:-} == k ]]; then
    cat vendor/base/text.lsrk oracle/matrix.lsrk oracle/vectors/matrix.lsrk oracle/matrix-limits.lsrk > "$s/matrix.lsrk"
else
    python3 oracle/matrix.py
fi
python3 oracle/audit.py "$s/matrix.lsrk"
"$LASER" test "$s/matrix.lsrk" --target=native64 --native-timeout-ms 3600000
"$LASER" verify "$s/matrix.lsrk" --target=native64 --lean --json > "$s/matrix.native64.json"
"$LASER" build "$s/matrix.lsrk" --target=native64 --release --lean --emit-abi "$s/matrix.abi" > "$s/matrix.native.log"
PATH="$s:$PATH" "$LASER" build "$s/matrix.lsrk" --target=wasm32 --release --lean -o "$s/matrix.wasm"
node oracle/wasm.js "$s/matrix.wasm"
for patch in 's/return 72+3/return 72+7/' 's/receiver==canvas/receiver!=canvas/' 's/return 40+6/return 40+7/'; do
    sed "$patch" "$s/matrix.lsrk" > "$s/changed_matrix.lsrk"
    if "$LASER" test "$s/changed_matrix.lsrk" --target=native64 --native-timeout-ms 3600000 > "$s/matrix.refusal" 2>&1; then
        echo "undetected matrix mutation $patch"
        exit 1
    fi
    grep -m1 'FAIL test_ea_' "$s/matrix.refusal"
done

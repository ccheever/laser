#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
source oracle/env.sh
for f in $(find vendor/layout vendor/text -name "*.lsrk"); do cmp "$f" "../../${f#vendor/}"; done
cmp vendor/base/text.lsrk ../../base/snapshot/006/text.lsrk
echo "base text snapshot 006"
bash oracle/join.sh >"$d/ct.lsrk"
duplicates=$(awk '/^(pub )?(fn|const|record|sum|owner) /{sub(/^pub /,"");sub(/^[^ ]+ /,"");sub(/[^A-Za-z_0-9].*/,"");print}' "$d/ct.lsrk"|sort|uniq -d)
if [[ -n $duplicates ]]; then echo "Duplicate K declarations $duplicates" >&2; exit 1; fi
cd "$d"
"$LASER" build ct.lsrk --release --lean --emit-abi . --static-lib libct.a >build.log
grep 'CheckIr sites approved' build.log
if [[ ${1:-} != bench ]]; then
    bash "$src/oracle/replay.sh" mutations | tee tests.json
    bash "$src/oracle/wasm.sh"
fi
if [[ ${1:-} == k-only ]]; then exit; fi
if [[ $(uname) == Darwin ]]; then
    : "${RUST_TREE:?}"
    export CARGO_NET_OFFLINE=true
    (cd "$RUST_TREE" && cargo build --offline --locked --release -p exact-text-coretext --message-format=json) >links
    rustc -O --edition=2021 --crate-type rlib --crate-name laser_ct ct.rs -Lnative=. -lstatic=ct
    python3 "$src/oracle/link.py" "$src/oracle/record.rs" record
    ./record "$@" | tee record.log
    gzip -dc "$src/oracle/utf.bin.gz" | cmp - utf.bin
    if [[ ${1:-} == bench ]]; then exit; fi
    bash "$src/oracle/tables.sh"
    for name in tables cmap; do gzip -dc "$src/oracle/$name.bin.gz" | cmp - "$name.bin"; done
    bash "$src/oracle/scalars.sh"
    for name in scalars clusters pens cache styles units fonts; do cmp "$src/oracle/$name.bin" "$name.bin"; done
    if [[ ${1:-} == diff ]]; then exit; fi
    bash "$src/oracle/suites.sh"
    CT_ABI="$d" python3 "$src/oracle/catalogue.py" | tee catalogue.log
    bash "$src/oracle/extra.sh"
    rm -f bypass.json
    python3 "$src/oracle/bypass.py" || echo "K bypass audit failed" >&2
else
    echo 'Skipping Apple Core Text Rust oracle and integration'
fi
python3 "$src/oracle/evidence.py" --product

#!/bin/bash
set -euo pipefail
# Relative environment paths belong to the invoking directory.
for name in CT_SCRATCH RUST_TREE CARGO_TARGET_DIR LASER_CACHE_DIR; do
    case ${!name-} in ""|/*) ;; *) export "$name=$PWD/${!name}" ;; esac
done
cd "$(dirname "$0")"
source oracle/env.sh
for f in $(find vendor/layout vendor/text -name "*.lsrk"); do cmp "$f" "../../${f#vendor/}"; done
# Report the newest byte-identical published copy. Do not accept forks.
for file in vendor/base/*.lsrk; do
    match=
    for snapshot in ../../base/snapshot/[0-9]*; do
        if cmp -s "$file" "$snapshot/${file##*/}"; then match=${snapshot##*/}; fi
    done
    if [[ -z $match ]]; then echo "Unpublished base file $file" >&2; exit 1; fi
    echo "$file snapshot $match"
done
bash oracle/join.sh >"$d/ct.lsrk"
duplicates=$(awk '/^(pub )?(fn|const|record|sum|owner) /{sub(/^pub /,"");sub(/^[^ ]+ /,"");sub(/[^A-Za-z_0-9].*/,"");print}' "$d/ct.lsrk"|sort|uniq -d)
if [[ -n $duplicates ]]; then echo "Duplicate K declarations $duplicates" >&2; exit 1; fi
cd "$d"
"$LASER" build ct.lsrk --release --lean --emit-abi . --static-lib libct.a >build.log
grep 'CheckIr sites approved' build.log
# Also check the direct record imports. The owner build supplies both
# generated interfaces and the library used by every live comparison.
"$LASER" build "$src/session.lsrk" --owner CtSession --release --lean --emit-abi . --static-lib libsession.a >session.log
"$LASER" build ct.lsrk --owner CtSession --release --lean --emit-abi . --static-lib libct.a >owner.log
python3 "$src/oracle/table_abi.py"
if [[ ${1:-} != bench ]]; then
    bash "$src/oracle/shared.sh"
    bash "$src/oracle/replay.sh" mutations | tee tests.json
    bash "$src/oracle/wasm.sh"
fi
if [[ ${1:-} == k-only ]]; then
    echo 'K replay only. No live Rust comparison or integration ran.'
    exit 0
fi
if [[ $(uname) == Darwin && ${1:-} != portable && -n ${RUST_TREE:-} && -f "$RUST_TREE/text/coretext/src/certify.rs" ]]; then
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
    bash "$src/oracle/apple_draw.sh"
    bash "$src/oracle/suites.sh"
    CT_ABI="$d" python3 "$src/oracle/catalogue.py" | tee catalogue.log
    bash "$src/oracle/extra.sh"
    rm -f bypass.json
    python3 "$src/oracle/bypass.py" || echo "K bypass audit failed" >&2
else
    echo 'INCOMPLETE. Apple Core Text oracle and integration did not run.' >&2
    if [[ ${1:-} == bench ]]; then echo 'No Rust benchmark ran.' >&2; exit 2; fi
    if [[ -n ${RUST_TREE:-} && -f "$RUST_TREE/text/coretext/src/certify.rs" ]]; then
        rustc -O --edition=2021 --crate-type rlib --crate-name laser_ct ct.rs -Lnative=. -lstatic=ct
        bash "$src/oracle/tables.sh" portable
        for name in tables cmap; do gzip -dc "$src/oracle/$name.bin.gz" | cmp - "$name.bin"; done
        echo 'Live Rust comparison covered raw OpenType tables only.' >&2
        exec python3 "$src/oracle/evidence.py" --product --tables
    fi
    echo 'No live Rust comparison ran. Only committed vectors were replayed.' >&2
    exec python3 "$src/oracle/evidence.py" --product
fi
python3 "$src/oracle/evidence.py" --product --apple

#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mkdir "$out/compare"
cd "$out/compare"
python3 "$g/oracle/base/look_fixture.py"
cp "$g/oracle/base/compare.rs" .
(
    cd "$RUST_TREE/game"
    rustc --edition 2021 -O -C overflow-checks=yes "$out/compare/compare.rs" -o "$out/compare/rust"
    COMPARE_ABI="$out/shared/equality-abi/equality_test.rs" \
        rustc --edition 2021 -O -C overflow-checks=yes "$g/oracle/base/compare_client.rs" \
        -Lnative="$out/shared" -lstatic=equality -o "$out/compare/client"
)
./rust > reference.txt
cmp "$g/oracle/base/compare.txt" reference.txt
./client > actual.txt
cmp reference.txt actual.txt
for fault in skip replace; do
    GC_COMPARE_CONTROL="$fault" ./client > "$fault.txt"
    if cmp -s reference.txt "$fault.txt"; then
        echo "accepted comparison $fault" >&2
        exit 1
    fi
    echo "refused comparison $fault"
done
cp "$g/oracle/base/box_ref.rs" .
(
    cd "$RUST_TREE/game"
    rustc --edition 2021 -O -C overflow-checks=yes "$out/compare/box_ref.rs" -o "$out/compare/box-ref"
    BOX_ABI="$out/shared/boxes-abi/boxes_test.rs" \
        rustc --edition 2021 -O -C overflow-checks=yes "$g/oracle/base/box_client.rs" \
        -Lnative="$out/shared" -lstatic=boxes -o "$out/compare/box-client"
)
./box-ref > box-reference.txt
cmp "$g/oracle/base/boxes.txt" box-reference.txt
./box-client > box-actual.txt
cmp box-reference.txt box-actual.txt
for fault in skip replace; do
    GC_BOX_CONTROL="$fault" ./box-client > "box-$fault.txt"
    if cmp -s box-reference.txt "box-$fault.txt"; then
        echo "accepted clone or cleanup $fault" >&2
        exit 1
    fi
    echo "refused clone or cleanup $fault"
done

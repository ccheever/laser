#!/bin/bash
# Keep the three-arm baseline separate from the faster native fault runs.
set -euo pipefail
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1
cd "$(dirname "$0")/.."
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
out=$(mktemp -d "$CARGO_TARGET_DIR/sweep.XXXXXXXX")
export TMPDIR="$out"
echo "$out"
(
    cd ..
    while read -r part; do cat "$part"; done < base/join
    while read -r part; do cat "$part"; done < base/data.join
    cat saves/head.lsrk
) > "$out/base"
{
    cat "$out/base"
    while read -r part; do cat "$part"; done < join
    cat oracle/prefix.lsrk oracle/small.lsrk oracle/refusals.lsrk oracle/tests.lsrk oracle/boundaries.lsrk
} > "$out/extra.lsrk"
(cd "$out" && "$LASER" test extra.lsrk) | tee "$out/extra.log"
ARCHIVE_SWEEP=1 MUTATIONS=40 bash oracle/audit.sh "$out/base" "$out"
awk -F'\t' 'FNR==1 && NR!=1 {next} {print $1,$2,$3,$4,$5,$6,$8}' OFS='\t' "$out"/*.lsrk.tsv > "$out/sweep.tsv"
cmp "$out/sweep.tsv" oracle/sweep.tsv

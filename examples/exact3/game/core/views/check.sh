#!/bin/bash
set -euo pipefail
export VIEWS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$LASER_CACHE_DIR" "$CARGO_TARGET_DIR"
export CARGO_TARGET_DIR="$(realpath "$CARGO_TARGET_DIR")" LASER_CACHE_DIR="$(realpath "$LASER_CACHE_DIR")"
export TMPDIR="$(mktemp -d "$CARGO_TARGET_DIR/views.XXXXXXXX")" PYTHONDONTWRITEBYTECODE=1
echo "$TMPDIR"
if [[ ${1:-check} != build ]]; then export RUST_TREE="$(realpath "${RUST_TREE:?}")"; fi
cd "$VIEWS"
mapfile -t parts < join
{ source oracle/prelude.sh; cat "${parts[@]}"; } > "$TMPDIR/views.lsrk"
cd "$TMPDIR"
for target in native64 wasm32; do
    "$LASER" verify views.lsrk --lean --target="$target" --json > "$target.json"
done
"$LASER" build views.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libviews.a > build.log
"$LASER" build views.lsrk --lean --release --target=wasm32 -o views.wasm
if [[ ${1:-check} == build ]]; then exit; fi
if [[ ${1:-check} == adapter ]]; then source "$VIEWS/oracle/adapter/test.sh"; exit; fi
cd "$VIEWS"
source oracle/harvest.sh
if [[ ${1:-check} == record ]]; then cp vectors "$VIEWS/oracle/vectors"; fi
cmp vectors "$VIEWS/oracle/vectors"
cat views.lsrk "$VIEWS/oracle/replay.lsrk" "$VIEWS/oracle/rig.lsrk" "$VIEWS/oracle/overlay.lsrk" "$VIEWS/oracle/private.lsrk" "$VIEWS/oracle/batches.lsrk" > tests.lsrk
python3 "$VIEWS/oracle/replay.py" vectors >> tests.lsrk
"$LASER" test tests.lsrk | tee tests.log
python3 "$VIEWS/oracle/evidence.py"

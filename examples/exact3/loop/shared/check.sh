#!/usr/bin/env bash
# Check the published shared K modules on both targets.
# bash check.sh        native tests in three arms, then dev and release wasm32 replays
# bash check.sh fault  the same with a shorter replay, for the mutation sweep
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
rounds=20000
[[ ${1:-} == fault ]] && rounds=3000
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
cp ../types.lsrk ./*.lsrk "$work"
native=$("$LASER" test "$work/unit_catalog_test.lsrk" --json)
python3 -c 'import json,sys; r=json.loads(sys.argv[1]); assert r["ok"] and r["failed"]==0 and len(r["arms"])==3, r; print("native", r["passed"], "tests", " ".join(r["arms"]))' "$native"
for profile in dev release; do
    "$LASER" build "$work/unit_catalog_test.lsrk" --$profile --lean --target=wasm32 -o "$work/catalog-$profile.wasm" >/dev/null
    echo "wasm32 $profile $(node oracle/catalog.js "$work/catalog-$profile.wasm" "$rounds")"
done

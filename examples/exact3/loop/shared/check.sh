#!/usr/bin/env bash
# Check the published shared K modules on both targets.
# bash check.sh        native tests in three arms, then dev and release wasm32 replays;
#                      writes evidence.json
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
replays=()
for profile in dev release; do
    "$LASER" build "$work/unit_catalog_test.lsrk" --$profile --lean --target=wasm32 -o "$work/catalog-$profile.wasm" >/dev/null
    counts=$(node oracle/catalog.js "$work/catalog-$profile.wasm" "$rounds")
    echo "wasm32 $profile $counts"
    replays+=("$profile $counts")
done
[[ ${1:-} == fault ]] && exit 0
python3 - "$native" "${replays[@]}" <<'EOF'
import hashlib, json, sys
from pathlib import Path
native = json.loads(sys.argv[1])
wasm = {}
for line in sys.argv[2:]:
    profile, calls, refused, stopped = line.split()
    wasm[profile] = dict(calls=int(calls), refused_loads=int(refused), stopped_edits=int(stopped))
sources = sorted(Path('.').glob('*.lsrk'))
evidence = dict(passed=True, command='bash check.sh',
                native=dict(command='laser test unit_catalog_test.lsrk --json', passed=native['passed'], arms=native['arms']),
                wasm32=dict(command='laser build unit_catalog_test.lsrk --{dev,release} --lean --target=wasm32 && node oracle/catalog.js catalog.wasm 20000',
                            rounds=20000, limit_catalogs=10, **wasm),
                sources={str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in sources})
Path('evidence.json').write_text(json.dumps(evidence, indent=2) + '\n')
EOF

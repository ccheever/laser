#!/usr/bin/env bash
# Check the published shared K modules on both targets.
# bash check.sh               native tests in three arms, then dev and release
#                             wasm32 replays of every module; writes evidence.json
# bash check.sh fault [name]  the same with a shorter replay, for the mutation
#                             sweep of unit_<name>.lsrk (catalog or controls)
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
rounds=20000
modules=(catalog controls)
if [[ ${1:-} == fault ]]; then
    rounds=3000
    [[ -n ${2:-} ]] && modules=("$2")
fi
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
cp ../types.lsrk ./*.lsrk "$work"
results=()
for m in "${modules[@]}"; do
    native=$("$LASER" test "$work/unit_${m}_test.lsrk" --json)
    python3 -c 'import json,sys; r=json.loads(sys.argv[1]); assert r["ok"] and r["failed"]==0 and len(r["arms"])==3, r; print(sys.argv[2], "native", r["passed"], "tests", " ".join(r["arms"]))' "$native" "$m"
    passed=$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["passed"])' "$native")
    for profile in dev release; do
        "$LASER" build "$work/unit_${m}_test.lsrk" --$profile --lean --target=wasm32 -o "$work/$m-$profile.wasm" >/dev/null
        counts=$(node "oracle/$m.js" "$work/$m-$profile.wasm" "$rounds")
        echo "$m wasm32 $profile $counts"
        results+=("$m $passed $profile $counts")
    done
done
[[ ${1:-} == fault ]] && exit 0
python3 - "${results[@]}" <<'EOF'
import csv, hashlib, json, sys
from pathlib import Path
modules = {}
for line in sys.argv[1:]:
    name, passed, profile, calls, refused, stopped = line.split()
    m = modules.setdefault(name, dict(
        native=dict(command=f'laser test unit_{name}_test.lsrk --json', passed=int(passed),
                    arms=['native-o3', 'native-asan-ubsan', 'pilot']),
        wasm32=dict(command=f'laser build unit_{name}_test.lsrk --{{dev,release}} --lean --target=wasm32 && node oracle/{name}.js {name}.wasm 20000', rounds=20000)))
    m['wasm32'][profile] = dict(calls=int(calls), refused_loads=int(refused), stopped_calls=int(stopped))
modules['catalog']['wasm32']['limit_catalogs'] = 10
# Every mutation sweep ledger explains each survivor in mutation-survivors.tsv order.
reasons = list(csv.DictReader(open('mutation-survivors.tsv'), delimiter='\t')) if Path('mutation-survivors.tsv').exists() else []
for name, m in modules.items():
    ledger = Path(f'oracle/unit_{name}-kmutate.tsv')
    if not ledger.exists():
        m['sweep'] = 'not run'
        continue
    rows = list(csv.DictReader(open(ledger), delimiter='\t'))
    lines = Path(f'unit_{name}.lsrk').read_text().splitlines()
    for r in rows:
        assert lines[int(r['line']) - 1].strip().startswith(r['source']), r
    key = lambda r: (r['file'], r['line'], r['was'], r['became'])
    survivors = [key(r) for r in rows if r['result'] == 'SURVIVED']
    explained = [key(r) for r in reasons if r['file'] == f'unit_{name}.lsrk' and r['reason'].strip()]
    assert survivors == explained, (name, survivors, explained)
    pending = [r for r in rows if r['result'] not in ('refused', 'SURVIVED')]
    m['sweep'] = dict(command=f"cd .. && kmutate shared/unit_{name}.lsrk --root . --max 500 --jobs 2 --run 'bash shared/check.sh fault {name}'",
                      seeded=len(rows), refused=len(rows) - len(survivors) - len(pending),
                      explained=len(survivors), timeout=len(pending))
sources = sorted(Path('.').glob('*.lsrk'))
evidence = dict(passed=True, command='bash check.sh', modules=modules,
                sources={str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in sources})
Path('evidence.json').write_text(json.dumps(evidence, indent=2) + '\n')
EOF

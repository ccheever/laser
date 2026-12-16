#!/usr/bin/env bash
# Check the published shared K modules on both targets.
# bash check.sh               native tests in three arms, then dev and release
#                             wasm32 replays of every module; writes evidence.json
# bash check.sh fault [name]  the same with a shorter replay, for the mutation
#                             sweep of one module (catalog, controls, load, owner,
#                             output or digest)
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
rounds=20000
modules=(catalog controls load owner output digest)
# Module files: unit_<name>.lsrk, process_output.lsrk for output and
# tree_digest.lsrk for digest.
stem() {
    case $1 in
        output) echo process_output ;;
        digest) echo tree_digest ;;
        *) echo "unit_$1" ;;
    esac
}
if [[ ${1:-} == fault ]]; then
    rounds=3000
    [[ -n ${2:-} ]] && modules=("$2")
fi
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
cp ../types.lsrk ./*.lsrk "$work"
# tree_digest.lsrk imports the vendored SHA-256 unchanged.
cp ../process/vendor/base/digest.lsrk "$work"
results=()
for m in "${modules[@]}"; do
    s=$(stem "$m")
    native=$("$LASER" test "$work/${s}_test.lsrk" --json)
    # Update 7: an entry error leaves failed at 0, so require the one entry
    # complete with every test passed.
    python3 -c 'import json,sys; r=json.loads(sys.argv[1]); e=r["entries"]; assert r["ok"] and r["failed"]==0 and r["entry_errors"]==0 and len(r["arms"])==3, r; assert [x["path"].rsplit("/",1)[-1] for x in e]==[sys.argv[3]+"_test.lsrk"] and e[0]["status"]=="complete" and e[0]["tests"] and all(t["status"]=="passed" for t in e[0]["tests"]) and len(e[0]["tests"])==r["passed"], e; print(sys.argv[2], "native", r["passed"], "tests", " ".join(r["arms"]))' "$native" "$m" "$s"
    passed=$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["passed"])' "$native")
    for profile in dev release; do
        "$LASER" build "$work/${s}_test.lsrk" --$profile --lean --target=wasm32 -o "$work/$m-$profile.wasm" >/dev/null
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
stem = lambda name: dict(output='process_output', digest='tree_digest').get(name, f'unit_{name}')
for line in sys.argv[1:]:
    name, passed, profile, calls, refused, stopped, *extra = line.split()
    m = modules.setdefault(name, dict(
        native=dict(command=f'laser test {stem(name)}_test.lsrk --json', passed=int(passed),
                    arms=['native-o3', 'native-asan-ubsan', 'pilot']),
        wasm32=dict(command=f'laser build {stem(name)}_test.lsrk --{{dev,release}} --lean --target=wasm32 && node oracle/{name}.js {name}.wasm 20000', rounds=20000)))
    m['wasm32'][profile] = dict(calls=int(calls), refused_loads=int(refused), stopped_calls=int(stopped))
    names = dict(catalog=[], controls=['limit_maps'], load=['kept_files', 'unit_names'], owner=['broken_tables', 'owned_paths', 'short_tables'],
                 output=['failure_texts', 'messages', 'short_messages', 'stopped_folds'],
                 digest=['short_scratches', 'content_keys', 'absent_inputs'])[name]
    assert len(extra) == len(names), (name, extra)
    m['wasm32'][profile].update(zip(names, map(int, extra)))
modules['catalog']['wasm32']['limit_catalogs'] = 10
# Every mutation sweep ledger explains each survivor in mutation-survivors.tsv order.
reasons = list(csv.DictReader(open('mutation-survivors.tsv'), delimiter='\t')) if Path('mutation-survivors.tsv').exists() else []
for name, m in modules.items():
    ledger = Path(f'oracle/{stem(name)}-kmutate.tsv')
    if not ledger.exists():
        m['sweep'] = 'not run'
        continue
    rows = list(csv.DictReader(open(ledger), delimiter='\t'))
    lines = Path(f'{stem(name)}.lsrk').read_text().splitlines()
    for r in rows:
        assert lines[int(r['line']) - 1].strip().startswith(r['source']), r
    key = lambda r: (r['file'], r['line'], r['was'], r['became'])
    survivors = [key(r) for r in rows if r['result'] == 'SURVIVED']
    explained = [key(r) for r in reasons if r['file'] == f'{stem(name)}.lsrk' and r['reason'].strip()]
    assert survivors == explained, (name, survivors, explained)
    pending = [r for r in rows if r['result'] not in ('refused', 'SURVIVED')]
    m['sweep'] = dict(command=f"cd .. && kmutate shared/{stem(name)}.lsrk --root . --max 500 --jobs 2 --timeout 120 --run 'bash shared/check.sh fault {name}'",
                      seeded=len(rows), refused=len(rows) - len(survivors) - len(pending),
                      explained=len(survivors), timeout=len(pending),
                      timeouts=[[r['line'], r['was'], r['became'], r['source']] for r in pending])
sources = sorted(Path('.').glob('*.lsrk'))
vendored = [Path('../process/vendor/base/digest.lsrk')]
evidence = dict(passed=True, command='bash check.sh', modules=modules,
                sources={str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in sources},
                vendored={str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in vendored})
Path('evidence.json').write_text(json.dumps(evidence, indent=2) + '\n')
EOF

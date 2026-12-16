# The shared modules and their generated dependencies are siblings.
(
    src=$(mktemp -d "$GROUP/.bindings.XXXXXXXX")
    trap 'rm -f "$src"/*.lsrk; rmdir "$src"' EXIT
    cd "$src"
    for module in arguments payload seal maker records shapes fields resourceinfo; do
        ln "$GROUP/../shared/$module.lsrk" .
    done
    for generator in shape seal_provider maker_provider; do
        python3 "$GROUP/../oracle/base/$generator.py" "$GROUP/.."
    done
    cat "$GROUP/oracle/sealed.imports" "$GROUP/native_owner.lsrk" "$GROUP/oracle/owner_replay.lsrk" "$GROUP/oracle/sealed_test.lsrk" > sealed.lsrk
    cat "$GROUP/oracle/resource.imports" "$GROUP/resource.lsrk" "$GROUP/oracle/resource_test.lsrk" > resource.lsrk
    cd "$TMPDIR"
    "$LASER" test "$src/sealed.lsrk" "$src/resource.lsrk" --json > bindings.json
    python3 - <<'PY'
import json
from pathlib import Path
report=json.loads(Path("bindings.json").read_text())
assert report['ok'] and report['test_report_version']==2
assert [Path(e['path']).stem for e in report['entries']]==["sealed","resource"]
for entry in report['entries']:
    assert entry['status']=='complete' and entry['tests']
    assert all(t['status']=='passed' for t in entry['tests'])
    print(Path(entry['path']).stem, len(entry['tests']), 'shared import tests passed')
PY
)

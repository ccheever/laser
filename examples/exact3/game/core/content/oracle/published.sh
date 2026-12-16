# Exercise each external module through the lead's sibling interface.
(
    src=$(mktemp -d "$GROUP/.published.XXXXXXXX")
    trap 'rm -f "$src"/*.lsrk; rmdir "$src"' EXIT
    cd "$src"
    for module in arguments payload seal parsed capture loadcontent initialised describe records shapes values gdr_core gdr_codec gdr_fields pubshape listing page_layout kind columnkind rowread lookdecode bake; do
        ln "$GROUP/../shared/$module.lsrk" .
    done
    for generator in shape seal_provider save_provider capture_provider loadcontent_provider describe_provider pubshape_provider listing_provider bake_provider; do
        python3 "$GROUP/../oracle/base/$generator.py" "$GROUP/.."
    done
    entries=()
    for unit in restore builder catalog decoding scopes; do
        cat "$GROUP/oracle/$unit.imports" "$GROUP/$unit.lsrk" "$GROUP/oracle/${unit}_test.lsrk" > "$unit.lsrk"
        entries+=("$src/$unit.lsrk")
    done
    python3 "$GROUP/oracle/published.py" >> restore.lsrk
    cd "$TMPDIR"
    "$LASER" test "${entries[@]}" --native-timeout-ms 3600000 --json > published.json
    python3 - "${entries[@]}" <<'PY'
import json,sys
from pathlib import Path
report=json.loads(Path("published.json").read_text())
assert report['ok'] and report['test_report_version']==2
assert [e['path'] for e in report['entries']]==sys.argv[1:]
for entry in report['entries']:
    assert entry['status']=='complete' and entry['tests']
    assert all(t['status']=='passed' for t in entry['tests'])
    print(Path(entry['path']).stem, len(entry['tests']), 'published import tests passed')
PY
)

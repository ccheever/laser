# Link the consumer to the shared provider inodes. The compiler requires
# sibling files and rejects symlinks. Keep all generated output in TMPDIR.
(
    src=$(mktemp -d "$GROUP/.roots.XXXXXXXX")
    trap 'rm -f "$src/registered.lsrk" "$src/registration.lsrk" "$src/data_shape.lsrk" "$src/calls.lsrk" "$src/argwire.lsrk" "$src/data_codec.lsrk" "$src/arguments.lsrk" "$src/payload.lsrk" "$src/roots.lsrk"; rmdir "$src"' EXIT
    for module in arguments payload calls argwire registration; do
        ln "$GROUP/../shared/$module.lsrk" "$src/$module.lsrk"
    done
    (cd "$src"; python3 "$GROUP/../oracle/base/wire_provider.py" "$GROUP/..")
    (cd "$src"; python3 "$GROUP/../oracle/base/shape.py" "$GROUP/..")
    cat "$GROUP/oracle/roots.imports" "$GROUP/ordinary.lsrk" "$GROUP/roots.lsrk" "$GROUP/oracle/roots_test.lsrk" "$GROUP/oracle/ordinary_test.lsrk" > "$src/roots.lsrk"
    # Each Game Data projection owns GDReader. Build the two consumers
    # separately and use the exact same game constant in both.
    {
        cat "$GROUP/oracle/registered.imports"
        grep '^const GC_CONTENT_ORDINARY:' "$GROUP/ordinary.lsrk"
        cat "$GROUP/registered.lsrk" "$GROUP/oracle/registered_test.lsrk"
    } > "$src/registered.lsrk"
    cd "$TMPDIR"
    "$LASER" test "$src/roots.lsrk" "$src/registered.lsrk" --json > imports.json
    python3 - <<'PYTHON'
import json
from pathlib import Path
report=json.loads(Path("imports.json").read_text())
assert report['ok'] and report['test_report_version']==2
assert [Path(e['path']).name for e in report['entries']]==['roots.lsrk','registered.lsrk']
assert all(e['status']=='complete' and all(t['status']=='passed' for t in e['tests']) for e in report['entries'])
assert [len(e['tests']) for e in report['entries']]==[4,1]
print('Five shared import cases passed')
PYTHON
)

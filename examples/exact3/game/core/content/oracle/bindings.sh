# The shared modules and their generated dependencies are siblings.
(
    src=$(mktemp -d "$GROUP/.bindings.XXXXXXXX")
    trap 'rm -f "$src"/*.lsrk; rmdir "$src"' EXIT
    cd "$src"
    for module in arguments payload seal maker records shapes fields resourceinfo held values diagnostics recording; do
        ln "$GROUP/../shared/$module.lsrk" .
    done
    for generator in shape seal_provider maker_provider recording_provider; do
        python3 "$GROUP/../oracle/base/$generator.py" "$GROUP/.."
    done
    cat "$GROUP/oracle/sealed.imports" "$GROUP/native_owner.lsrk" "$GROUP/oracle/owner_replay.lsrk" "$GROUP/oracle/sealed_test.lsrk" > sealed.lsrk
    cat "$GROUP/oracle/resource.imports" "$GROUP/resource.lsrk" "$GROUP/oracle/resource_test.lsrk" > resource.lsrk
    cat "$GROUP/oracle/style.imports" "$GROUP/style.lsrk" "$GROUP/oracle/style_test.lsrk" > style.lsrk
    {
        cat "$GROUP/oracle/look_error.imports"
        grep "^const GC_CONTENT_NONE:" "$GROUP/authoring.lsrk"
        sed -n "/^fn gc_content_print(/,/^$/p" "$GROUP/display.lsrk"
        sed -n "/^fn gc_content_digest_text(/,/^$/p" "$GROUP/refusals.lsrk"
        cat "$GROUP/look_error.lsrk" "$GROUP/oracle/look_error_test.lsrk"
    } > look_error.lsrk
    cat "$GROUP/oracle/tracking.imports" "$GROUP/tracking.lsrk" "$GROUP/oracle/tracking_test.lsrk" > tracking.lsrk
    cd "$TMPDIR"
    "$LASER" test "$src/sealed.lsrk" "$src/resource.lsrk" "$src/style.lsrk" "$src/look_error.lsrk" "$src/tracking.lsrk" --json > bindings.json
    python3 - <<'PY'
import json
from pathlib import Path
report=json.loads(Path("bindings.json").read_text())
assert report['ok'] and report['test_report_version']==2
assert [Path(e['path']).stem for e in report['entries']]==["sealed","resource","style","look_error","tracking"]
for entry in report['entries']:
    assert entry['status']=='complete' and entry['tests']
    assert all(t['status']=='passed' for t in entry['tests'])
    print(Path(entry['path']).stem, len(entry['tests']), 'shared import tests passed')
PY
)

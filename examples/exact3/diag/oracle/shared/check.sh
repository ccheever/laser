if [ -n "${CHECK_ENV:-}" ]; then source "$CHECK_ENV"; fi
source oracle/env.sh
work=$(mktemp -d "$TMPDIR/diagnostic.XXXXXX")
trap 'rm -rf "$work"' EXIT
cp shared/diagnostic.lsrk "$work"
cat oracle/shared/client.lsrk oracle/shared/vectors > "$work/client.lsrk"
if [ "${1:-}" != fault ]; then
    "$LASER" test "$work/client.lsrk" --target=native64 --json > "$s/shared-tests.json"
    python3 - "$s/shared-tests.json" <<'PY'
import json,sys
data=json.load(open(sys.argv[1]))
entry,=data['entries']
assert data['test_report_version']==2 and data['entry_errors']==0 and data['ok']
assert entry['status']=='complete' and len(entry['tests'])==data['passed']==36
assert all(t['status']=='passed' for t in entry['tests'])
print(data['passed'], 'shared diagnostic tests passed')
PY
    for target in native64 wasm32; do
        "$LASER" verify "$work/client.lsrk" --target="$target" --lean --json > "$s/shared-$target.json"
    done
fi
"$LASER" build "$work/client.lsrk" --target=wasm32 --lean --release -o "$work/client.wasm"
node oracle/wasm.js "$work/client.wasm"

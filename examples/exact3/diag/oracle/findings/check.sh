if [ -n "${CHECK_ENV:-}" ]; then source "$CHECK_ENV"; fi
source oracle/env.sh
work=$(mktemp -d "$TMPDIR/findings.XXXXXX")
trap 'rm -rf "$work"' EXIT
cp shared/findings.lsrk vendor/base/text.lsrk "$work"
cat oracle/findings/client.lsrk oracle/findings/vectors > "$work/client.lsrk"
if [ "${1:-}" = fault ]; then
    "$LASER" build "$work/client.lsrk" --target=wasm32 --lean --dev -o "$work/client.wasm"
    node oracle/wasm.js "$work/client.wasm"
    exit
fi
"$LASER" test "$work/client.lsrk" --target=native64 --json > "$s/findings-tests.json"
python3 - "$s/findings-tests.json" <<'PY'
import json,sys
data=json.load(open(sys.argv[1]))
entry,=data['entries']
assert data['test_report_version']==2 and data['entry_errors']==0 and data['ok']
assert entry['status']=='complete' and len(entry['tests'])==data['passed']==38
assert len(data['arms'])==3 and all(t['status']=='passed' for t in entry['tests'])
print(data['passed'], 'finding tests passed')
PY
for target in native64 wasm32; do
    "$LASER" verify "$work/client.lsrk" --target="$target" --lean --json > "$s/findings-$target.json"
done
"$LASER" build "$work/client.lsrk" --target=wasm32 --lean --release -o "$work/client.wasm"
node oracle/wasm.js "$work/client.wasm" > "$s/findings-wasm.log"
grep '^38 Wasm tests passed$' "$s/findings-wasm.log"

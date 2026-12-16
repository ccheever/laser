#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PYTHONDONTWRITEBYTECODE=1
if [[ $(uname -s) == Darwin ]]; then export CCC_OVERRIDE_OPTIONS=x-fuse-ld=lld; fi
export TMPDIR="${CARGO_TARGET_DIR:?}/seam-audit"
mkdir -p "$TMPDIR"

if [[ $# -eq 0 ]]; then
    set -- failure presence launch_env request_http upload request_socket \
        request_socket_native local_network retirement process secrets listen \
        request_preload canvas store/socket store/presence auth encoding fetch_template fetch_template_native grants \
        normalized text lib store request source canvas_capture fetches fetches_native shared/data shared/native shared/state
fi
for module in "$@"; do
    [[ "$module" == shared/data || "$module" == shared/native || "$module" == shared/state ]] || grep -Fqx "$module" order order-native || exit 1
    options=(--jobs 1)
    runner=fault_run
    case "$module" in
        shared/data) runner=shared_check ;;
        shared/native) runner=slots_check ;;
        shared/state) runner=state_check; options+=(--fast "python3 oracle/state_check.py fast") ;;
        failure|presence|fetch_template_native|lib) runner=fault ;;
    esac
    report="$TMPDIR/${module//\//_}.tsv"
    status=0
    rm -f "$report"
    kmutate "$module.lsrk" --root . --seed 1 --max 40 \
        "${options[@]}" --run "python3 oracle/$runner.py $module" --out "$report" || status=$?
    python3 - "$report" "$status" <<'PY'
import csv, sys
from collections import Counter
def records(path):
    with open(path) as f:
        return list(csv.DictReader(f, delimiter="\t"))
def key(r):
    return tuple(r[k] for k in ("file","line","was","became"))
known=Counter(key(r) for r in records("mutation-survivors.tsv") if r["reason"].strip())
faults=records(sys.argv[1])
assert faults and len(faults)=={"lib.lsrk":17,"fetch_template_native.lsrk":38}.get(faults[0]["file"],40)
assert all(f["result"] in ("refused","SURVIVED") for f in faults)
assert not (Counter(key(f) for f in faults if f["result"]=="SURVIVED")-known)
assert int(sys.argv[2])==int(any(f["result"]=="SURVIVED" for f in faults))
PY
done

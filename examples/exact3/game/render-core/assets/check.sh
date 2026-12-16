#!/bin/bash
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
export CARGO_TARGET_DIR="${RC_GROUP_TARGET:-$CARGO_TARGET_DIR}"
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-.}/rust}"
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1
export PATH="$HOME/.bun-1.4.5/bin:$PATH"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export TMPDIR="$CARGO_TARGET_DIR"
mode=${1:-check}
case "$mode" in
    bench) python3 ../oracle/group.py bench; python3 oracle/debug.py bench; exec python3 oracle/integrate.py bench ;;
    integration) exec python3 oracle/integrate.py ;;
    build|smoke|record|generated) exec python3 ../oracle/group.py "$mode" ;;
    check) ;;
    *) exit 2 ;;
esac

# Each arm uses a separate scratch workspace. Run both to completion
# even if one fails. The lead supplies its own integration report.
status=0
if [[ "${RC_JOIN_CHECK:-}" != 1 ]]; then
    proof=$(mktemp "$CARGO_TARGET_DIR/asset-proof.XXXXXXXX")
    python3 oracle/integrate.py "$proof" &
    integration=$!
fi
python3 ../oracle/group.py check || status=1
python3 oracle/debug.py || status=1
python3 oracle/contracts.py || status=1
python3 oracle/receipts.py || status=1
if [[ -n "${integration:-}" ]]; then
    wait "$integration" || status=1
    if [[ "$status" == 0 ]]; then
        python3 - "$proof" <<'PYTHON'
import json, sys
from pathlib import Path
path = Path("evidence.json")
data = json.loads(path.read_text())
data["rungs"]["3"] = json.loads(Path(sys.argv[1]).read_text())
path.write_text(json.dumps(data,indent=2)+"\n")
PYTHON
    fi
fi
exit "$status"

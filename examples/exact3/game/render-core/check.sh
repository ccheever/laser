#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
work=$(mktemp -d "$CARGO_TARGET_DIR/render.XXXXXXXX")
export TMPDIR="$work"
echo "Build and logs in $work"
export PATH="$HOME/.bun-1.4.5/bin:$PATH"
mode=${1:-check}
case "$mode" in
    profile|bench)
        python3 oracle/imports.py "$work"
        python3 oracle/join.py "$work" build
        python3 oracle/schedule/check.py "$work" "$mode"
        if [[ "$mode" == bench ]]; then (cd storage && ./check.sh bench); fi
        exit 0 ;;
    check|build) ;;
    *) echo "usage: ./check.sh [check|build|bench|profile]" >&2; exit 2 ;;
esac
python3 oracle/imports.py "$work"
failed=0
python3 oracle/join.py "$work" "$mode" || failed=1
python3 oracle/schedule/check.py "$work" "$mode" || failed=1
if [[ "$failed" == 1 ]]; then exit 1; fi
if [[ "$mode" == check ]]; then
    python3 - "$work" <<'END'
from pathlib import Path
import sys, json
work=Path(sys.argv[1])
report=json.loads((work/'schedule.json').read_text())
report['joined']=json.loads((work/'joined.json').read_text())
Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
END
fi

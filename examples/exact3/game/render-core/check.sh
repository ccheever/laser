#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-rust}}"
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
        python3 oracle/imports.py "$work" "$mode"
        python3 oracle/join.py "$work" build
        python3 oracle/schedule/check.py "$work" "$mode"
        if [[ "$mode" == bench ]]; then (cd storage && ./check.sh bench); fi
        exit 0 ;;
    check|build) ;;
    *) echo "usage: ./check.sh [check|build|bench|profile]" >&2; exit 2 ;;
esac
python3 oracle/imports.py "$work" "$mode"
failed=0
python3 oracle/join.py "$work" "$mode" || failed=1
if [[ "$mode" == check && -d "$work/examples/exact3/game/render-core" ]]; then
    (cd "$work/examples/exact3/game/render-core" && python3 oracle/schedule/check.py "$work" "$mode") || failed=1
else
    python3 oracle/schedule/check.py "$work" "$mode" || failed=1
fi
if [[ "$failed" == 1 ]]; then exit 1; fi
if [[ "$mode" == check ]]; then
    python3 - "$work" <<'END'
from pathlib import Path
import sys, json
work=Path(sys.argv[1])
report=json.loads((work/'schedule.json').read_text())
report['joined']=json.loads((work/'joined.json').read_text())
staged=work/'examples/exact3/game/render-core/storage/evidence.json'
if staged.is_file() and 'storage' in report['joined']['group_checks']:
    storage=json.loads(staged.read_text())
    for key in ('compiler','exact3','rustc'):
        assert storage[key]==report[key]
    report['storage']=storage['rungs']
    Path('storage/evidence.json').write_bytes(staged.read_bytes())
for group,cases in report['rungs']['3'].get('group_cases',{}).items():
    assert group in report['joined']['group_checks']
    data=json.loads((staged.parents[1]/group/'evidence.json').read_text())
    for key in ('compiler','exact3','rustc'):
        assert data[key]==report[key]
    combined=report['rungs']['3']
    data['rungs']['3']={k:combined[k] for k in ['archive_sha256','programs','packages','exact_game_post_selected']}
    data['rungs']['3'].update(cases=cases,command='./check.sh at render-core root')
    report[group]=data['rungs']
    (Path(group)/'evidence.json').write_text(json.dumps(data,indent=2)+'\n')
Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
END
fi

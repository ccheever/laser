#!/bin/bash
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
cd "$(dirname "$0")"
export CARGO_TARGET_DIR="${RC_GROUP_TARGET:-$CARGO_TARGET_DIR}"
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-.}/rust}"
if [[ -x "$HOME/.bun-1.4.5/bin/bun" ]]; then export PATH="$HOME/.bun-1.4.5/bin:$PATH"; fi
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export TMPDIR="$CARGO_TARGET_DIR"
mode=${1:-check}
case "$mode" in
    build|smoke|record|bench|sweep|check) ;;
    *) echo "usage: ./check.sh [build|smoke|record|bench|sweep|check]" >&2; exit 2 ;;
esac
cmp vendor/passes.lsrk ../shared/contracts/passes.lsrk
if [[ "${RC_JOIN_CHECK:-}" != 1 ]]; then
    python3 - <<'PY'
from pathlib import Path
latest = max(p for p in Path('../../../base/snapshot').iterdir() if p.name.isdigit() and p.is_dir())
for path in [Path('vendor/base/merge.lsrk'), Path('../vendor/base/text.lsrk')]:
    assert path.read_bytes() == (latest/path.name).read_bytes(), path
print('Base snapshot', latest.name)
PY
fi
if [[ "$mode" == build ]]; then
    python3 - <<'BUILD'
import os, subprocess, sys, tempfile
from pathlib import Path
sys.path.insert(0, '../oracle')
from group import source
work = Path(tempfile.mkdtemp(dir=os.environ['CARGO_TARGET_DIR'], prefix='passes-build.'))
print('K artifacts in', work, flush=True)
(work/'passes.lsrk').write_text(source(Path.cwd()))
for arch, args in [('native64',['--emit-abi','abi','--static-lib','libpasses.a']),
                   ('wasm32',['-o','passes.wasm'])]:
    subprocess.run([os.environ['LASER'], 'build', 'passes.lsrk', '--release', '--lean',
                    '--target='+arch, *args], cwd=work, check=True)
BUILD
    exit 0
fi
if [[ "$mode" == sweep ]]; then
    exec python3 oracle/rows.py sweep "${@:2}"
fi
python3 ../oracle/group.py "$mode"
if [[ "$mode" == check && "${RC_JOIN_CHECK:-}" != 1 ]]; then
    python3 oracle/rows.py check
    python3 oracle/integrate.py
fi

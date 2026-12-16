#!/usr/bin/env bash
if [[ -n "$LANE_ROOT" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/webprojection"
mkdir -p "$TMPDIR"
dest=$(mktemp -d "$TMPDIR/roots.XXXXXXXX")
mkdir "$dest/dep"
cp roots.lsrk "$dest/"
cp ../types.lsrk ../shared/plan_view.lsrk "$dest/dep/"
# The painted walk depends on this predicate, not the page writer
# or its nodes graph. Replay all of its committed stock vectors.
{
    echo 'from "types.lsrk" import WebSpan'
    grep '^const WEB_PROJECTION_NONE' routes.lsrk
    sed -n '/^pub fn web_projection_painted_region(/,/^$/p' document.lsrk
} > "$dest/predicate.k"
cp oracle/root_cases.lsrk "$dest/tests.k"
python3 -B - "$dest" <<'PY'
from pathlib import Path
import sys
sys.path.insert(0,'oracle')
import painted
out=Path(sys.argv[1])
(out/"dep/webactive.lsrk").write_text(painted.active_module())
with (out/"tests.k").open("a") as f:
    print(painted.replay(),file=f)
PY
cd "$dest"
cat > assemble <<'SCRIPT'
set -e
grep '^from ' roots.lsrk > dep/trial.lsrk
cat predicate.k >> dep/trial.lsrk
grep -v '^from ' roots.lsrk >> dep/trial.lsrk
cat tests.k >> dep/trial.lsrk
"$LASER" test dep/trial.lsrk --native-timeout-ms 3600000 --json
SCRIPT
kmutate roots.lsrk --root . --timeout 3600 --max "${1:-4}" --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; . ./assemble' --out "$TMPDIR/roots.lsrk.tsv"

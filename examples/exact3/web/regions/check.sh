#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false
export BUN_CONFIG_NO_INSTALL=1 CARGO_NET_OFFLINE=true
# The session owner appends a socket name plus pid and a clock reading.
# Keep that path independent of the nested integration workspace.
export REGIONS_TEST_TMP="${REGIONS_TEST_TMP:-$CARGO_TARGET_DIR}"
export TMPDIR="$CARGO_TARGET_DIR/regions-tmp"
mkdir -p "$TMPDIR"
if [[ ${1:-} == combined ]]; then
    cd ..
    PYTHONPATH=oracle exec python3 -B - <<'PYJOIN'
import csv,json,join,os
from pathlib import Path
wanted={"embed","chunks","sanitize","pages","routing","regions"}
groups=[r["group"] for r in csv.DictReader(open("GROUPS.tsv"),delimiter="\t") if r["group"] in wanted]
assert set(groups)==wanted
log={"groups":groups}
join.build(groups,Path(os.environ["TMPDIR"]),log)
Path("regions/combined.json").write_text(json.dumps(log,indent=2)+"\n")
PYJOIN
fi
exec python3 -B oracle/check.py "$@"

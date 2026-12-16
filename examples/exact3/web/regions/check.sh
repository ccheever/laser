#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false
export BUN_CONFIG_NO_INSTALL=1 CARGO_NET_OFFLINE=true
# The session owner appends a socket name plus pid and a clock reading.
# Keep that path independent of the nested integration workspace.
export REGIONS_TEST_TMP="${REGIONS_TEST_TMP:-$CARGO_TARGET_DIR}"
mkdir -p "$CARGO_TARGET_DIR"
TMPDIR=$(mktemp -d "$CARGO_TARGET_DIR/regions.XXXXXXXX")
export TMPDIR
# Keep each run's reference, Cargo lock, build products and logs private.
# Leave the captured logs for failing suites under the caller's target.
export CARGO_TARGET_DIR="$TMPDIR/build"
mkdir -p "$CARGO_TARGET_DIR"
echo "Region check workspace $TMPDIR" >&2
if [[ ${1:-} == combined ]]; then
    cd ..
    PYTHONPATH=oracle exec python3 -B - <<'PYJOIN'
import csv,json,join,os
from pathlib import Path
wanted={"embed","chunks","sanitize","pages","routing","events","controls","hooks","active","regions"}
groups=[r["group"] for r in csv.DictReader(open("GROUPS.tsv"),delimiter="\t") if r["group"] in wanted]
assert set(groups)==wanted
log={"groups":groups}
join.build(groups,Path(os.environ["TMPDIR"]),log)
Path("regions/combined.json").write_text(json.dumps(log,indent=2)+"\n")
PYJOIN
fi
exec python3 -B oracle/check.py "$@"

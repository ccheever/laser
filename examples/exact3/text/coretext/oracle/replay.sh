#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
source oracle/env.sh
tmp=$(mktemp -d "$TMPDIR/replay.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
{ bash oracle/join.sh; sed '/^from /d' shared/tests/client.lsrk; cat oracle/replay.lsrk oracle/face_cases.lsrk; python3 oracle/pressure.py; } >"$tmp/replay.lsrk"
python3 oracle/embed.py oracle/utf.bin.gz >>"$tmp/replay.lsrk"
if [[ ${1:-} == mutations ]]; then
    python3 oracle/mutations.py "$tmp/replay.lsrk" "$d/mutations.json" >"$tmp/mutants.lsrk"
    cat "$tmp/mutants.lsrk" >>"$tmp/replay.lsrk"
fi
cd "$tmp"
"$LASER" test replay.lsrk --native-timeout-ms 3600000 --json | tee report.json
python3 - <<'CHECK'
import json, re
from pathlib import Path
t = json.loads(Path("report.json").read_text())
assert t["test_report_version"] == 2 and t["ok"] and not t["entry_errors"]
entry, = t["entries"]
assert entry["path"] == "replay.lsrk" and entry["status"] == "complete"
tests = entry["tests"]
expected = re.findall(r"^pub fn (test_\w+)\(", Path("replay.lsrk").read_text(), re.M)
assert expected and sorted(expected) == sorted(r["name"] for r in tests)
assert len(tests) == t["passed"] and all(r["status"] == "passed" for r in tests)
CHECK

#!/bin/bash
# A downstream client gets the published siblings alone.
set -euo pipefail
mkdir -p "$d/shared"
cd "$d/shared"
cp "$src/shared/"{coretext,measure}.lsrk "$src/shared/tests/client.lsrk" "$src/oracle/draw_abi.lsrk" .
"$LASER" test client.lsrk --native-timeout-ms 3600000 --json >client.json
python3 - <<'PY'
import json, re
from pathlib import Path
t=json.loads(Path("client.json").read_text())
entry,=t["entries"]
expected=re.findall(r"^pub fn (test_\w+)\(",Path("client.lsrk").read_text(),re.M)
assert t["ok"] and not t["entry_errors"] and t["test_report_version"]==2
assert entry["status"]=="complete" and entry["path"]=="client.lsrk"
assert t["passed"]==len(expected)>0 and all(x["status"]=="passed" for x in entry["tests"])
assert sorted(expected)==sorted(x["name"] for x in entry["tests"])
print("Shared client passed",t["passed"])
PY
"$LASER" build draw_abi.lsrk --release --lean --emit-abi . --static-lib libdraw.a >client-build.log
head -1 client-build.log

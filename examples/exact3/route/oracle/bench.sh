source "$(dirname "$0")/env.sh"
"$CC" -O3 -ffp-contract=off -c "$S/native/route.c" -o "$S/bench.o"
export ROUTE_BINDINGS="$S/native/route.rs"
route_oracle "$PWD/oracle/bench.rs" --cfg route_bench -C link-arg="$S/bench.o" -o "$S/bench"
python3 - <<'PY'
import json,os
from pathlib import Path
s=Path(os.environ['S'])
with (s/'vectors.jsonl').open() as f:
    for line in f:
        q=json.loads(json.loads(line)[0])
        if q["op"]=="run" and len(q["steps"])==25:
            (s/'workload.jsonl').write_text(line)
            break
    else: raise RuntimeError("missing navigation sequence")
PY
python3 - <<'PY'
import os, subprocess, sys
from pathlib import Path
s = Path(os.environ["S"])
for mode in ("rust", "k", "k", "rust", "rust", "k"):
    with (s/"workload.jsonl").open("rb") as data:
        child = subprocess.Popen([s/"bench", mode], stdin=data)
        _, status, usage = os.wait4(child.pid, 0)
        child.returncode = os.waitstatus_to_exitcode(status)
        assert child.returncode == 0
        print(usage.ru_maxrss * (1 if sys.platform == "darwin" else 1024), "maximum resident set size", flush=True)
PY

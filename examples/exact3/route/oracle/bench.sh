source "$LANE_ROOT/lane-env.sh"
source oracle/env.sh
clang -O3 -ffp-contract=off -c "$S/native/route.c" -o "$S/bench.o"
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
for mode in rust k k rust rust k; do
    /usr/bin/time -l "$S/bench" "$mode" < "$S/workload.jsonl" 2> "$S/rss"
    grep "maximum resident set size" "$S/rss"
done

#!/usr/bin/env bash
set -eu
export S=$(mktemp -d "$CARGO_TARGET_DIR/gbmut.XXXXXXXX")
trap 'rm -rf "$S"' EXIT
GB_TAGS=filter python3 oracle/replay.py
python3 - <<'PY'
from pathlib import Path
import os,re
path=Path(os.environ['S'])/'replay.lsrk'
s=path.read_text()
parts=re.split(r'(?=^(?:pub )?fn )',s,flags=re.M)
with path.open('w') as f:
    print(Path('sampling.lsrk').read_text(),file=f)
    for part in parts:
        if re.match(r'(?:pub )?fn (gb_unpack|gb_samples|test_graph_|test_filter_)',part):
            print(part,file=f)
PY
"$LASER" test "$S/replay.lsrk" --native-timeout-ms 10000 --json >"$S/result" || { head -c 500 "$S/result"; exit 1; }

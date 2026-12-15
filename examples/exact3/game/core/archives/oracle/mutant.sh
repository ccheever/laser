#!/bin/bash
set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1
d=$(mktemp -d "$CARGO_TARGET_DIR/fault.XXXXXXXX")
export TMPDIR="$d"
python3 - "$1" "$d/focus.lsrk" <<'PY'
from pathlib import Path
import sys
from oracle.focus import focus
src=Path(sys.argv[1]).read_text() + ''.join(Path(f).read_text() for f in Path("join").read_text().splitlines())
src+=''.join(Path('oracle/'+f+'.lsrk').read_text() for f in ['prefix','small','refusals','tests'])
import re
import os
key=os.environ["FILE"].split(".")[0]
cases={"capture":["capture","publish","limits"],"names":["prefixes","names","name_room","tracker"],"format":["assembly","spans","compact","content"],"assemble":["runs","assembly"],"frozen":["compact","capacity","refusals","freeze","duplicate"],"saver":["worker","windows","effects"],"tracker":["tracker","adopt","reclaim","windows"],"writer":["writer","small","splice"],"compaction":["sparse","rewrite"],"session":["requests","error_text"],"effects":["effects","freeze"]}
tests=["test_gc_archives_"+c for c in cases[key]]
Path(sys.argv[2]).write_text(focus(src,tests))
PY
"$LASER" test "$d/focus.lsrk"

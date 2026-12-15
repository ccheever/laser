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
src+=''.join(Path('oracle/'+f+'.lsrk').read_text() for f in ['prefix','small','tests'])
import re
tests=re.findall(r'^pub fn (test_gc_\w+)',src,re.M)
Path(sys.argv[2]).write_text(focus(src,tests))
PY
"$LASER" test "$d/focus.lsrk"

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
cases={"capture":["capture","publish","limits"],"names":["prefixes","names","name_room","tracker"],"format":["assembly","min_columns","spans","compact","content"],"assemble":["runs","assembly"],"frozen":["compact","capacity","refusals","freeze","duplicate"],"saver":["worker","windows","effects"],"tracker":["tracker","saturation","adopt","reclaim","windows"],"writer":["writer","small","splice","unsorted","equal_start","radix"],"compaction":["sparse","rewrite"],"session":["requests","error_text"],"effects":["effects","freeze"]}
extra=os.environ.get("ARCHIVE_SWEEP")
if extra:
    src+=Path('oracle/boundaries.lsrk').read_text()
    cases[key]+={"names":["key_edges"],"saver":["idle"],"session":["routes"],"tracker":["recovery_edges"],"effects":["no_effect"],"capture":["replies"],"compaction":["compaction_edges"],"writer":["writer_edges"],"format":["root_edges","format_faults"],"frozen":["compact_edges"],"assemble":["assembly_edges"]}.get(key,[])
tests=["test_gc_archives_"+c for c in cases[key]]
body=focus(src,tests)
if extra:
    body+='\npub fn gc_archives_audit_run() -> u32:\n'
    for i,test in enumerate(tests):
        body+=f'\tif not {test}(): return {i+1}\n'
    body+='\treturn 0\n'
Path(sys.argv[2]).write_text(body)
PY
if [[ -n ${ARCHIVE_SWEEP:-} ]]; then
    cd "$d"
    value=$("$LASER" run focus.lsrk --entry gc_archives_audit_run)
    [[ $value == 0 ]]
else
    "$LASER" test "$d/focus.lsrk"
fi

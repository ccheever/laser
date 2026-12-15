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
cases={"capture":["capture","publish","limits"],"names":["prefixes","names","name_room","tracker"],"format":["assembly","min_columns","attempt_order","spans","compact","content","refusals","duplicate"],"assemble":["runs","assembly"],"frozen":["compact","capacity","refusals","freeze","duplicate"],"saver":["worker","windows","effects"],"tracker":["tracker","saturation","adopt","reclaim","windows"],"writer":["writer","small","splice","unsorted","equal_start","radix","page_edges"],"compaction":["sparse","rewrite"],"session":["requests","error_text"],"effects":["effects","freeze"]}
extra=os.environ.get("ARCHIVE_SWEEP")
if extra:
    # Every K test, the whole Rust-labelled corpus and the recorded writes,
    # natively, in one entry.
    more=Path('oracle/boundaries.lsrk').read_text()
    src+=more+Path('oracle/corpus.lsrk').read_text()+Path('oracle/corpus_tests.lsrk').read_text()
    src+=Path('oracle/writes.lsrk').read_text()+Path('oracle/writes_tests.lsrk').read_text()
    tests=re.findall(r'^pub fn (test_gc_archives_\w+)\(\)',Path('oracle/tests.lsrk').read_text()+more,flags=re.M)
else:
    tests=["test_gc_archives_"+c for c in cases[key]]
body=focus(src,tests+(['gc_archives_corpus_run','gc_archives_writes_run'] if extra else []))
if extra:
    body+='\npub fn gc_archives_audit_run() -> u32:\n'
    for i,test in enumerate(tests):
        body+=f'\tif not {test}(): return {i+1}\n'
    body+='\tlet w=gc_archives_writes_run()\n\tif w!=0: return 100000000+w\n'
    body+='\treturn gc_archives_corpus_run()\n'
Path(sys.argv[2]).write_text(body)
PY
if [[ -n ${ARCHIVE_SWEEP:-} ]]; then
    cd "$d"
    # An optimized native executable: laser run builds without optimization.
    "$LASER" build focus.lsrk --exe audit --entry gc_archives_audit_run --release > /dev/null
    python3 -c 'import subprocess,sys; r=subprocess.run(["./audit"],text=True,stdout=subprocess.PIPE,timeout=300); sys.exit(0 if r.returncode==0 and r.stdout.strip()=="0" else 1)'
else
    python3 -c 'import os,subprocess,sys; r=subprocess.run([os.environ["LASER"],"test",sys.argv[1]],timeout=120); sys.exit(r.returncode)' "$d/focus.lsrk"
fi

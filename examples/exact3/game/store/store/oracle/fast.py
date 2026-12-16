"""Cheapest checks first for future edits. No Rust build or regeneration."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile

import schema

with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
    folder=Path(tmp)
    if sys.argv[1]=='store/schema_owner.lsrk':
        # Native owner methods need a host. Reject invalid K before linking it.
        subprocess.run([os.environ['LASER'],'check',schema.assemble(folder)],check=True)
    else:
        assert sys.argv[1]=='store/state.lsrk'
        sys.path[0]=str(Path('oracle').resolve())
        import run
        from mutation import exercise
        paths=['types','shared/loan','base/page/table','store/change','store/column','store/state']
        code=run.join(Path(p+'.lsrk') for p in paths)
        oracle=Path('store/oracle')
        replay=(oracle/'replay.lsrk').read_text()
        check=replay[replay.index('fn gs_check_store_meta'):replay.index('fn gs_replay_published')]
        cases=''.join(s for s in (oracle/'vectors.csv').read_text().splitlines(True) if s.startswith('edits,'))
        tests,_=run.generate(cases)
        src=folder/'edits.lsrk'
        src.write_text(code+'\n'+check+'\n'+tests['edits'])
        exercise(src)

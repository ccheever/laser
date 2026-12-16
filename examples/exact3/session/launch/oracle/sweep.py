"""Run only this source's cases when checking a single kmutate candidate."""
from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile
import render
from replay_result import complete

name = sys.argv[1]
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as directory:
    file = Path(directory)/'probe.lsrk'
    if name=='identity':
        source = Path('identity.lsrk').read_text()
        for i,line in enumerate(Path('oracle/vectors.jsonl').read_text().splitlines()):
            tag,*args = json.loads(line)
            if tag=='digest':
                source += f'\npub fn test_ses_launch_digest_{i}() -> bool:\n'+render.digest_case(*args)
        file.write_text(source)
        result = subprocess.check_output([os.environ['LASER'],'test',file,'--json'],text=True)
        assert complete(json.loads(result),file)['ok']
    else:
        os.environ['CARGO_TARGET_DIR']=directory
        sys.argv[1:]=['replay']
        import check

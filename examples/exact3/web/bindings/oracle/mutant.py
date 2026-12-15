"""Run inside kmutate's copy with the fixed Rust answers."""
import json,os,sys,tempfile
from pathlib import Path
sys.argv.append('mutant')
import check
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as d:
    check.work=Path(d)
    for src in Path('vendor').rglob('*.lsrk'):
        (check.work/src.name).write_bytes(src.read_bytes())
    body='\n'.join(p.read_text() for p in sorted(Path('.').glob('*.lsrk')))
    check.replay(body,json.loads(Path('oracle/vectors.json').read_bytes()))

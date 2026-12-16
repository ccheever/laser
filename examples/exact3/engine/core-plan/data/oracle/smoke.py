"""A mutation must reach the same vector comparisons as the baseline."""
import json
import os
from pathlib import Path
import subprocess
import tempfile
from source import implementation
from replay import tests

with tempfile.TemporaryDirectory() as dirname:
    path=Path(dirname)/'replay.lsrk'
    path.write_text(implementation()+tests(Path('oracle/vectors.tsv').read_text()))
    run=subprocess.run([os.environ['LASER'],'test',str(path),'--json'],text=True,stdout=subprocess.PIPE)
    if run.returncode:
        print(run.stdout[-2000:])
        raise SystemExit(run.returncode)
    result=json.loads(run.stdout)
    entry,=result['entries']
    assert result['ok'] and result['passed']>0 and entry['status']=='complete'

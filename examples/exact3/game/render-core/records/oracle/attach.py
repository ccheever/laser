"""Bind sweep results to the same implementation and compiler as the differential."""
import hashlib
import json
from pathlib import Path
import sys

sys.path.insert(0,str(Path.cwd().parent/'oracle'))
from group import source
from sweep import audit

p=Path('evidence.json')
report=json.loads(p.read_text())
assert report['source_sha256']==hashlib.sha256(source(Path.cwd()).encode()).hexdigest()
report['rungs']['2']['sweep']=dict(command='./check.sh sweep', **audit())
p.write_text(json.dumps(report,indent=2)+'\n')

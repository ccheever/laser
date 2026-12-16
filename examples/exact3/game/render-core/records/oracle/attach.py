"""Bind sweep results to the same implementation and compiler as the differential."""
import hashlib
import json
from pathlib import Path
import sys

sys.path.insert(0,str(Path.cwd().parent/'oracle'))
from linked import source
import csv, os

p=Path('evidence.json')
report=json.loads(p.read_text())
assert report['source_sha256']==hashlib.sha256(source(Path.cwd()).encode()).hexdigest()
with Path('oracle/kmutate.tsv').open() as f:
    rows=list(csv.DictReader(f,delimiter='\t'))
report['rungs']['2']['sweep']=dict(compiler=os.getenv('K_PIN') or os.environ['LASER_PIN'],
    sha256=Path('oracle/sweep.sha256').read_text().strip(),tried=len(rows),
    equivalent=sum(r['result']=='SURVIVED' for r in rows),refused=sum(r['result']=='refused' for r in rows))
assert min(report['rungs']['2']['generated'].values())>=1_000_000
p.write_text(json.dumps(report,indent=2)+'\n')

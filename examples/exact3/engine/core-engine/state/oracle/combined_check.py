"""Check the group's join.list with the lead's assembler and current siblings."""
import hashlib, json, os, sys
from pathlib import Path
import check

here=Path.cwd()
os.chdir('..')
sys.path.insert(0,str(Path('oracle').resolve()))
import combined

order=[]
body=combined.assemble(combined.manifest(),order)
assert set('state/'+f for f in (here/'join.list').read_text().splitlines())<=set(order)
assert order.count('types.lsrk')==1
os.chdir(here)
check.report.update(order=order,joined_sha256=hashlib.sha256(body.encode()).hexdigest())
check.build('combined',body)
(check.tmp/'combined.json').write_text(json.dumps(check.report,indent=2)+'\n')

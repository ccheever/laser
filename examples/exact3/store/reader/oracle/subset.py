"""Use the first twin heads, stale session, selector and moving retry witnesses."""
from pathlib import Path
import os
s=Path(os.environ['S'])
with (s/'subset.lsrk').open('w') as out:
 out.write((s/'full.lsrk').read_text())
 for name,take in [('chain',[1,2,11,12]),('images',[1,4,13,16,20,34])]:
  tests=(s/(name+'.lsrk')).read_text().split('pub fn test_sr_')
  for i in take:out.write('pub fn test_sr_'+tests[i])
 out.write(Path('oracle/boundary.lsrk').read_text())

"""Recheck both possible or-to-and edits on the surviving guard line."""
from pathlib import Path
import json
from focus import focus

here=Path(__file__).parent
def check(c,body):
    fixture=(here/'limits.lsrk').read_text()
    original=(here.parent/'session.lsrk').read_text()
    line=next(s for s in original.splitlines() if 'not ks_grad_valid_rows(rows) or' in s)
    prog=focus(body,original,fixture)+fixture
    assert prog.count(line)==1 and line.count(' or ')==2
    path=c.work/'guard.lsrk'
    path.write_text(prog)
    assert json.loads(c.run(c.laser,'test',path,'--json'))['ok']
    refusals=[]
    for i in [0,1]:
        a,b,d=line.split(' or ')
        replacement=a+(' and ' if i==0 else ' or ')+b+(' and ' if i==1 else ' or ')+d
        path=c.work/f'guard_{i}.lsrk'
        path.write_text(prog.replace(line,replacement))
        test=json.loads(c.run(c.laser,'test',path,'--json',rejected=True))
        assert test['failed'] and test['arms']==c.arms
        refusals.append(replacement.strip())
    return refusals

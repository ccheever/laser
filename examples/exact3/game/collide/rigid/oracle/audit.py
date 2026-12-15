"""Fail closed on a missing baseline, a new timeout or an unexplained survivor."""
import csv,re
from pathlib import Path

def audit(run, here, s, wide):
    limit=40 if wide else 12
    files=sorted(f.name for f in here.glob('*.lsrk'))
    log=run('bash','oracle/sweep.sh',limit,*files,cwd=here)
    (s/'sweep.log').write_text(log)
    def rows(path):
        with path.open() as f:
            return list(csv.DictReader(f,delimiter='\t'))
    key=lambda r: tuple(r[k] for k in ('file','line','was','became'))
    allowed={key(r) for r in rows(here/'mutation-survivors.tsv') if r['reason']}
    possible={file:int(n) for file,n in re.findall(r'kmutate: (\S+): (\d+) possible faults',log)}
    assert set(possible)==set(files),possible
    totals={}
    for file in files:
        results=rows(s/'sweep'/(file+'.tsv'))
        assert len(results)==min(limit,possible[file]),file
        refused=sum(r['result']=='refused' for r in results)
        passed=[key(r) for r in results if r['result']=='SURVIVED']
        timeout=[key(r) for r in results if r['result']=='timeout']
        assert refused+len(passed)+len(timeout)==len(results)
        assert set(passed)<=allowed,set(passed)-allowed
        assert set(timeout)<={('window.lsrk','14','<','<=')},timeout
        totals[file]=dict(refused=refused,equivalent=passed,timeout=timeout)
    return totals

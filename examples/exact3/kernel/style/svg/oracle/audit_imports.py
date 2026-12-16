"""Check the exact changed declarations and documented equivalent cases."""
from pathlib import Path
import json
import published

def audit(api):
    here=Path(__file__).parent
    data=json.loads((here/'published.json').read_text())
    if data['inputs']!=published.digest(api):
        print('Historical published sweep. Run python3 -B svg/oracle/published.py from style to refresh.')
        return dict(current=False)
    lines=(here.parent/'published.lsrk').read_text().splitlines()
    rows=data['results']
    assert len(rows)==40
    survivors=[]
    for r in rows:
        assert r['file']=='svg/published.lsrk'
        assert lines[int(r['line'])-1].strip()==r['source']
        assert r['result'] in ('refused','SURVIVED')
        if r['result']=='SURVIVED':
            survivors.append((r['line'],r['was'],r['became']))
    assert survivors==[('55','>=','>'),('102','row.tag!=28','false'),('108','>','>=')],survivors
    return dict(current=True,tried=len(rows),refused=len(rows)-len(survivors),equivalent=len(survivors))

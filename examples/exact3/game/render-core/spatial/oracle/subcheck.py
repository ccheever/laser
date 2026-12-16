"""Check live subscriber requests independently."""
import sys
import rowcheck
import linked
from pathlib import Path
import json

if __name__=='__main__':
    name='subscribers.lsrk'
    base=rowcheck.code
    rowcheck.code=lambda unit:linked.supplied(base(unit))
    run=rowcheck.run(name,sys.argv[1])
    if run:
        p=Path('evidence.json')
        data=json.loads(p.read_text())
        data['rungs']['2']['typed_tables'][name]=run
        p.write_text(json.dumps(data,indent=2)+'\n')

"""Reproduce the slow loop mutation with a finite poisoned-workspace witness."""
import json
from pathlib import Path
from guards import oracle,digest,run,rows,variants,signature
def check():
    slow=[r for p in Path("mutations").glob("*.tsv") for r in rows(p) if float(r["seconds"])>=120]
    sample=('inheritance.lsrk','102','and','or')
    assert all(signature(r)==sample for r in slow),slow
    test='\n'+(oracle/'progress.lsrk').read_text()
    original=Path('norm.lsrk').read_text()
    mutant,=variants(dict(zip(('file','line','was','became','source'),(*sample,''))))
    cached=oracle/'progress.json'
    known=json.loads(cached.read_text()) if cached.exists() else {}
    result={}
    for expected,src in enumerate([original,mutant]):
        code=digest(src+test)
        status=known[code] if code in known else run(('walk',src+test))[1]
        assert status==expected
        result[code]=status
    Path('progress.json').write_text(json.dumps(result,sort_keys=True,indent=2)+'\n')
if __name__=='__main__':check()

"""Reproduce slow loop mutations using finite tests on the failure path."""
import json
from pathlib import Path
from guards import oracle,digest,run,rows,variants,signature
samples={('inheritance.lsrk','102','and','or'):'progress.lsrk',
         ('view.lsrk','90','and','or'):'progress_view.lsrk'}
def check():
    slow=[r for p in Path("mutations").glob("*.tsv") for r in rows(p) if float(r["seconds"])>=120]
    assert all(signature(r) in samples for r in slow),slow
    original=Path('norm.lsrk').read_text()
    cached=oracle/'progress.json'
    known=json.loads(cached.read_text()) if cached.exists() else {}
    result={}
    for sample,path in samples.items():
        test='\n'+(oracle/path).read_text()
        mutant,=variants(dict(zip(('file','line','was','became','source'),(*sample,''))))
        for expected,src in enumerate([original,mutant]):
            code=digest(src+test)
            status=known[code] if code in known else run((path,src+test))[1]
            assert status==expected
            result[code]=status
    Path('progress.json').write_text(json.dumps(result,sort_keys=True,indent=2)+'\n')
if __name__=='__main__':check()

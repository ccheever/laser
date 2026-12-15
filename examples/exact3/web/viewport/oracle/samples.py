"""Check the two recorded passes of the default kmutate sample."""
from collections import Counter
from pathlib import Path
from recheck import table,key

def samples():
    base=Path('oracle/audit/current')
    equivalent={key(r) for r in table(Path('mutation-survivors.tsv')) if r['reason'].strip()}
    first=Counter()
    final=Counter()
    repeated=[]
    def identities(rows):
        return [(key(r),r['class'],r['source']) for r in rows]
    for name in Path('order').read_text().splitlines():
        lines=Path(name).read_text().splitlines()
        rows=table(base/(name+'.tsv'))
        assert len(rows)==40
        assert all(r['file']==name and r['source']==lines[int(r['line'])-1].strip() for r in rows)
        assert all(r['result'] in ('refused','SURVIVED') for r in rows)
        first.update(r['result'] for r in rows)
        path=base/'repeat'/(name+'.tsv')
        if path.exists():
            repeated.append(name)
            second=table(path)
            assert identities(rows)==identities(second)
            rows=second
        for r in rows:
            assert r['result']=='refused' or (r['result']=='SURVIVED' and key(r) in equivalent),key(r)
        final.update(r['result'] for r in rows)
    return dict(seed=1,initial=dict(first),reran=repeated,final=dict(final))

if __name__=='__main__': print(samples())

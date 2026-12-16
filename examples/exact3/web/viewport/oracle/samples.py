"""Separate the current mutation evidence from unchanged historical units."""
from collections import Counter
import json
from pathlib import Path
from recheck import table,key

def samples(audit):
    seams=json.loads(Path('oracle/audit/seams/audit.json').read_text())
    assert seams['trials']==audit['seams_review']['trials']
    edited=Path('round2.order').read_text().splitlines()
    assert set(edited)==set(audit['trials'])
    equivalent={key(r) for r in table(Path('mutation-survivors.tsv')) if r['reason'].strip()}
    initial,final,history=Counter(),Counter(),Counter()
    shared=Counter()
    repeated=[]
    def identities(rows):
        return [(key(r),r['class'],r['source']) for r in rows]
    for name in Path('order').read_text().splitlines():
        if name=='peers.lsrk':
            assert all(s.startswith('from ') for s in Path(name).read_text().splitlines())
            continue
        changed=name in edited
        group='round2' if changed else 'seams' if name in seams['trials'] else 'current'
        base=Path('oracle/audit')/group
        review=audit if changed else seams
        lines=Path(name).read_text().splitlines()
        rows=table(base/(name+'.tsv'))
        assert len(rows)==40
        assert all(r['file']==name and r['source']==lines[int(r['line'])-1].strip() for r in rows)
        if changed: initial.update(r['result'] for r in rows)
        path=base/'repeat'/(name+'.tsv')
        if path.exists():
            if changed: repeated.append(name)
            second=table(path)
            assert identities(rows)==identities(second)
            rows=second
        for r in rows:
            outcome=r['result']
            if group!='current' and outcome=='SURVIVED':
                results=[t[-1] for t in review['retested'] if tuple(t[:4])==key(r)]
                assert results and set(results)<={'refused','equivalent'},key(r)
                if set(results)=={'refused'}: outcome='refused'
            assert outcome=='refused' or (outcome=='SURVIVED' and key(r) in equivalent),key(r)
            (final if changed else shared if group=='seams' else history)[outcome]+=1
    return dict(seed=1,initial=dict(initial),reran=repeated,final=dict(final),
        unchanged=[dict(compiler=audit['historical_review']['compiler'],directory='current',results=dict(history)),
                   dict(compiler=seams['compiler'],directory='seams',results=dict(shared))])

if __name__=='__main__': print(samples(json.loads(Path('oracle/audit.json').read_text())))

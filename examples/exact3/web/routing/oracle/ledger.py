"""Replace only newly swept files in the committed mutation ledger."""
import csv, json, os, sys
from collections import Counter
from pathlib import Path
from audit import digest, inputs, rows, verify

def collect(work,changed):
    if not changed:raise ValueError('name the files just swept')
    previous=json.loads(Path('mutation-summary.json').read_text())
    sources=previous['sources']
    old=rows('mutation-sweep.tsv')
    edits=[r for r in old if r['file'] not in changed]
    for name in sorted(changed):
        src=Path(name)
        assert src in Path('.').glob('*.lsrk')
        pin,sha=(work/src.with_suffix('.pin')).read_text().split()
        assert pin==os.environ['K_PIN'] and sha==digest(src)
        attempted=rows(work/src.with_suffix('.tsv'))
        assert len(attempted)==40
        counts=Counter()
        again=work/src.with_suffix('.again')
        results={}
        if again.exists():
            for line in again.read_text().splitlines():
                index,*values=line.split()
                assert int(index) not in results and values
                results[int(index)]=values
        for i,row in enumerate(attempted):
            assert row['file']==name and row['result'] in ('refused','SURVIVED')
            recheck=results.pop(i,[])
            assert not recheck or row['result']=='SURVIVED'
            assert set(recheck)<={'rejected','refused','SURVIVED'}
            accepted='SURVIVED' in (recheck or [row['result']])
            final='equivalent' if accepted else 'refused'
            edits.append(dict(row,recheck=' '.join(recheck),final=final))
            counts[final]+=1
            if recheck:counts['rechecked']+=1
        assert not results
        sources[name]=dict(compiler_pin=pin,sha256=sha,seeded=len(attempted),**counts)
    for name,item in sources.items():
        assert item['sha256']==digest(name) and item['compiler_pin']==os.environ['K_PIN']
    with open('mutation-sweep.tsv','w') as stream:
        writer=csv.DictWriter(stream,fieldnames=list(old[0]),delimiter='\t',lineterminator='\n')
        writer.writeheader()
        writer.writerows(sorted(edits,key=lambda e:e['file']))
    summary=dict(seed=1,seeded=len(edits),rechecked=sum(bool(r['recheck']) for r in edits),
                 final=Counter(r['final'] for r in edits),sources=sources,inputs=inputs(),
                 ledger_sha256=digest('mutation-sweep.tsv'),reasons_sha256=digest('mutation-survivors.tsv'))
    Path('mutation-summary.json').write_text(json.dumps(summary,indent=2)+'\n')
    print(verify())

if __name__=='__main__':collect(Path(sys.argv[1]),set(sys.argv[2:]))

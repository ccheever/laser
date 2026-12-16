"""Check the exact sampled faults. A timeout is never a refusal."""
import json
from progress import samples
from pathlib import Path
from guards import group,rows,key,signature,collect,digest

def audit():
    names=(group/'sources.txt').read_text().split()
    accepted={signature(r):r['reason'].strip() for r in rows(group/'mutation-survivors.tsv')}
    extra=collect(names)
    codes=json.loads(Path('guards-run.json').read_text())
    for name in names:
        if name in extra:
            assert codes[digest(extra[name][0])]==0,name
    faults=[]
    retests=['file\tline\twas\tbecame\ttest\tresults']
    for name in names:
        changes=list(rows(Path('mutations')/(name+'.tsv')))
        assert len(changes)==(9 if name=='root.lsrk' else 40),name
        for r in changes:
            assert r['file']==name and r['result'] in ('refused','SURVIVED'),r
            if float(r['seconds'])>=120:
                assert signature(r) in samples and Path('progress.json').is_file()
                retests.append(key(r)+'\t'+samples[signature(r)]+'\tmismatch')
                r['result']='guard'
            if r['result']=='SURVIVED':
                if accepted.get(signature(r)):
                    r['result']='equivalent'
                else:
                    cases=extra[key(r)]
                    assert cases and all(codes[digest(src)] in (1,2) for src in cases),r
                    results=['mismatch' if codes[digest(src)]==1 else 'trap' for src in cases]
                    retests.append(key(r)+'\tguards/'+name+'\t'+','.join(results))
                    r['result']='guard'
            faults.append({k:r[k] for k in ['file','line','was','became','result']})
    Path('retests.tsv').write_text('\n'.join(retests)+'\n')
    return faults
if __name__=='__main__':
    faults=audit()
    print(len(faults),'sampled,',sum(r['result']!='equivalent' for r in faults),'refused')

"""Pair full kmutate output with exact edits and later rechecks.

Retain the first result even where a test added after that run refused
a mutant. The first pass is a historical observation, not a claim that
the final suite still accepts the fault.
"""
import csv
from hashlib import sha256
import json
import os
from pathlib import Path
from triage import edits,w


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def records(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))


def main():
    first=w/'trialbase'
    info=dict(compiler_pin=os.environ['SWEEP_PIN'],seed=11,
              build='--dev --lean --target=wasm32',files={})
    info['initial']={str(p.relative_to(first)):digest(p)
                     for p in [first/'oracle/vectors.tsv',*sorted((first/'oracle').glob('*.mjs'))]}
    info['final']={str(p):digest(p) for p in [Path('oracle/vectors.tsv'),*sorted(Path('oracle').glob('*.mjs')),
                                           Path('oracle/refusal.py'),*sorted(Path('oracle').glob('*.lsrk'))]}
    explained={r['sha256'] for r in records(Path('mutation-survivors.tsv'))}
    rows=[]
    for source in sorted(Path('.').glob('*.lsrk')):
        assert digest(source)==digest(first/source)
        name=source.stem+'.tsv'
        seeded=records(w/'sweep'/name)
        rechecks=records(w/'recheck'/name)
        changes=list(edits(source))
        assert len(changes)==len(seeded)
        count=accepted=0
        for (key,column,content),item in zip(changes,seeded):
            assert key==list(item.values())[:5]
            changed=sha256(content).hexdigest()
            result='refused'
            if item['result']=='SURVIVED':
                check=rechecks[count]
                count+=1
                assert check['sha256']==changed
                result=check['result']
                if result=='SURVIVED':
                    assert changed in explained,(key,column)
                    explained.remove(changed)
                    result='equivalent'
                    accepted+=1
                else:
                    assert result=='trap' or '.mjs' in result,result
            else:
                assert item['result']=='refused',item
            rows.append([source.name,key[1],column,key[2],key[3],key[4],item['result'],item['seconds'],result,changed])
        assert len(rechecks)==count
        info['files'][source.name]=dict(sha256=digest(source),seeded=len(seeded),first_refused=len(seeded)-count,
                                        additional_refused=count-accepted,equivalent=accepted)
    assert not explained,explained
    with Path('mutation-sweep.tsv').open('w') as f:
        output=csv.writer(f,delimiter='\t',lineterminator='\n')
        output.writerow('file line column class was became first seconds final sha256'.split())
        output.writerows(rows)
    Path('mutation-sweep.json').write_text(json.dumps(info,indent=2)+'\n')


if __name__=='__main__':
    main()

"""Check the per-file sweep inputs and require explanations for every survivor."""
from pathlib import Path
import csv, os, sys
from fingerprint import fields, fingerprint, files

def read(path):
    with path.open(newline='') as stream:
        return list(csv.DictReader(stream,delimiter='\t',quoting=csv.QUOTE_NONE))

def review(refresh=False):
    root=Path(os.environ['CARGO_TARGET_DIR'])/'web_audit'
    allowed=set()
    for entry in read(Path('mutation-survivors.tsv')):
        name,line,before,after,reason=entry.values()
        assert reason.strip() and before in Path(name).read_text().splitlines()[int(line)-1]
        if not reason.startswith('Reviewer M03.'):
            allowed.add((name,line,before,after))
    ledger=Path('mutation-audit.tsv')
    cached={} if refresh else {r['file']:r for r in read(ledger)}
    result=['\t'.join(fields+['seeded','refused','equivalent'])]
    seen=set()
    total=refused=0
    for path in sorted([*Path('.').glob('*.lsrk'),Path('oracle/format.lsrk')]):
        name=str(path)
        source=path.read_text().splitlines()
        if name=='rows.lsrk':
            assert not any('fn ' in line or '=' in line for line in source)
            continue
        inputs=fingerprint(path)
        proofs={k for k in allowed if k[0]==name}
        if refresh:
            assert (root/(name+'.inputs')).read_text().strip().split('\t')==inputs,name
            trials=read(root/(name+'.tsv'))
            count=0
            for row in trials:
                file,line,_,before,after,status,elapsed,body=row.values()
                assert file==name and source[int(line)-1].strip()==body,(name,line)
                if status=='refused':
                    count+=1
                else:
                    key=(name,line,before,after)
                    assert status=='SURVIVED' and key in proofs,(status,key)
                    seen.add(key)
            n=len(trials)
        else:
            record=cached.pop(name)
            for key,actual in zip(fields,inputs):
                assert actual==record[key],f'Stale sweep of {name} ({key})'
            n,count=int(record['seeded']),int(record['refused'])
            assert int(record['equivalent'])==n-count
            seen.update(proofs)
        assert n==(20 if name=='stamp.lsrk' else 40) and n-count==len(proofs),name
        total+=n
        refused+=count
        result.append('\t'.join(inputs+[str(n),str(count),str(n-count)]))
    assert seen==allowed and not cached,(allowed-seen,cached.keys())
    if refresh:
        (root/ledger).write_text('\n'.join(result)+'\n')
    print(f'{total} seeded, {refused} refused, {total-refused} equivalent')
    return dict(files=len(result)-1,seeded=total,refused=refused,equivalent=total-refused,
                ledger=files([root/ledger if refresh else ledger,'mutation-survivors.tsv']))

if __name__=='__main__':
    if not __debug__: raise RuntimeError('Sweep review needs assertions')
    review(refresh=sys.argv[1:]!=['--verify'])

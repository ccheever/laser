"""Check committed kmutate observations against source and surviving equivalences."""
import csv, hashlib, json
from pathlib import Path
from collections import Counter

def read_tsv(path):
    with path.open() as f: return list(csv.DictReader(f,delimiter='\t'))

def collect(root,work):
    rows=[]
    hashes={}
    for src in sorted(root.glob('*.lsrk')):
        hashes[src.name]=hashlib.sha256(src.read_bytes()).hexdigest()
        batch=read_tsv(work/(src.stem+'.tsv'))
        assert batch and all(r['file']==src.name for r in batch)
        for row in batch:
            del row['seconds']
            rows.append(row)
    with (root/'oracle/kmutate.tsv').open('w') as f:
        writer=csv.DictWriter(f,delimiter='\t',fieldnames=list(rows[0]),lineterminator='\n')
        writer.writeheader()
        writer.writerows(rows)
    (root/'oracle/measured.json').write_text(json.dumps(hashes,indent=2)+'\n')

def inspect(root):
    rows=read_tsv(root/'oracle/kmutate.tsv')
    hashes=json.loads((root/'oracle/measured.json').read_text())
    survivors=read_tsv(root/'mutation-survivors.tsv')
    def identity(r):return tuple(r[k] for k in ['file','line','was','became'])
    assert sorted(map(identity,survivors))==sorted(identity(r) for r in rows if r['result']=='SURVIVED')
    assert all(r['result'] in ['refused','SURVIVED'] for r in rows)
    counts=Counter()
    for src in sorted(root.glob('*.lsrk')):
        assert hashes[src.name]==hashlib.sha256(src.read_bytes()).hexdigest(),src
        lines=src.read_text().splitlines()
        for row in rows:
            if row['file']==src.name:
                assert lines[int(row['line'])-1].strip()==row['source'].strip(),row
                counts[src.name]+=1
        assert counts[src.name]
    return dict(command='./oracle/mutate.sh '+' '.join(Path(f).stem for f in sorted(counts)),seed=417,
                sample_cap=40,counts=counts,refused=len(rows)-len(survivors),equivalent=len(survivors))

if __name__=='__main__':
    import os
    root=Path.cwd()
    collect(root,Path(os.environ['CARGO_TARGET_DIR'])/'account_origin')
    print(inspect(root))

"""Check committed kmutate observations against source and surviving equivalences.

Each K file keeps the sweep made for its current text, with the compiler
it ran under. A file whose text changed is swept again; the others keep
their rows (COMPILER.md, update 6: the sweep measures the check, not the
compiler)."""
import csv, hashlib, json, os
from pathlib import Path
from collections import Counter

def read_tsv(path):
    with path.open() as f: return list(csv.DictReader(f,delimiter='\t'))

def digest(src):
    return hashlib.sha256(src.read_bytes()).hexdigest()

def stale(root):
    """The K files whose text differs from the text last swept."""
    measured=json.loads((root/'oracle/measured.json').read_text())
    force=os.environ.get('AO_KMUTATE_ALL')=='1'
    return [src.stem for src in sorted(root.glob('*.lsrk'))
            if force or measured.get(src.name,{}).get('sha256')!=digest(src)]

def collect(root,work,files):
    """Replace the rows and hashes of `files` with the sweep in `work`."""
    names={f+'.lsrk' for f in files}
    path=root/'oracle/kmutate.tsv'
    rows=[r for r in read_tsv(path) if r['file'] not in names] if path.exists() else []
    measured=json.loads((root/'oracle/measured.json').read_text())
    for src in sorted(root.glob('*.lsrk')):
        if src.name not in names: continue
        batch=read_tsv(work/(src.stem+'.tsv'))
        assert batch and all(r['file']==src.name for r in batch)
        for row in batch:
            del row['seconds']
            rows.append(row)
        measured[src.name]=dict(sha256=digest(src),compiler=os.environ['K_PIN'])
    order={src.name:i for i,src in enumerate(sorted(root.glob('*.lsrk')))}
    rows.sort(key=lambda r:order[r['file']])
    with path.open('w') as f:
        writer=csv.DictWriter(f,delimiter='\t',fieldnames=list(rows[0]),lineterminator='\n')
        writer.writeheader()
        writer.writerows(rows)
    measured={k:measured[k] for k in sorted(measured) if k in order}
    (root/'oracle/measured.json').write_text(json.dumps(measured,indent=2)+'\n')

def inspect(root):
    rows=read_tsv(root/'oracle/kmutate.tsv')
    measured=json.loads((root/'oracle/measured.json').read_text())
    survivors=read_tsv(root/'mutation-survivors.tsv')
    def identity(r):return tuple(r[k] for k in ['file','line','was','became'])
    assert sorted(map(identity,survivors))==sorted(identity(r) for r in rows if r['result']=='SURVIVED')
    assert all(r['result'] in ['refused','SURVIVED'] for r in rows)
    counts=Counter()
    for src in sorted(root.glob('*.lsrk')):
        assert measured[src.name]['sha256']==digest(src),src
        lines=src.read_text().splitlines()
        for row in rows:
            if row['file']==src.name:
                assert lines[int(row['line'])-1].strip()==row['source'].strip(),row
                counts[src.name]+=1
        assert counts[src.name]
    return dict(command='./oracle/mutate.sh '+' '.join(Path(f).stem for f in sorted(counts)),seed=417,
                sample_cap=40,counts=counts,refused=len(rows)-len(survivors),equivalent=len(survivors),
                compiler={k:v['compiler'] for k,v in measured.items()})

if __name__=='__main__':
    import sys
    root=Path.cwd()
    files=sys.argv[1:]
    if files: collect(root,Path(os.environ['CARGO_TARGET_DIR'])/'account_origin',files)
    print(inspect(root))

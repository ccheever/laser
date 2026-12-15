"""Retain each sample with its own compiler pin until the source or cases change."""
from pathlib import Path
import csv, hashlib, json, os, re
from mutate import names, sweep

root=Path(__file__).resolve().parent.parent
manifest=root/'mutation-pins.json'
ledger=root/'mutation-audit.tsv'

def digest(text):
    return hashlib.sha256(text.encode()).hexdigest()

def fingerprint(source,tests):
    # Include the hand-written test helpers, their callers and generated
    # vector cases for this module. A sibling's new cases do not invalidate
    # a recorded sample of an unchanged file.
    used=set(names(source))
    blocks={ns[0]:b.strip() for b in re.split(r'\n(?=[^ \t\n])',tests) if (ns:=names(b))}
    refs={k:set(re.findall(r'\b\w+\b',b)) for k,b in blocks.items()}
    while True:
        extra={k for k in blocks if refs[k]&used}-used
        if not extra: break
        used.update(extra)
    todo=list(used.intersection(blocks))
    while todo:
        extra=(refs[todo.pop()]&blocks.keys())-used
        todo.extend(extra)
        used.update(extra)
    return dict(source=digest(source),cases=digest('\n'.join(blocks[k] for k in sorted(used&blocks.keys()))))

def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))

def record(work,deps,tests,parts,force=()):
    old=json.loads(manifest.read_text())
    saved=read(ledger)
    keys={p:fingerprint((root/p).read_text(),tests) for p in parts}
    assert set(force)<=set(parts)
    changed=[p for p in parts if p in force or old.get(p,{}).get('inputs')!=keys[p]]
    fresh=sweep(work,deps,tests,changed) if changed else []
    rows=[]
    pins={}
    for p in parts:
        sample=[r for r in (fresh if p in changed else saved) if r['file']==p]
        assert len(sample)==8 and all(r['result']=='refused' for r in sample),p
        sha=digest(json.dumps(sample,sort_keys=True))
        if p in changed:
            pins[p]=dict(inputs=keys[p],compiler=os.environ['K_PIN'],audit=sha)
        else:
            assert old[p]['audit']==sha,p
            pins[p]=old[p]
        print('swept' if p in changed else 'retained',p,pins[p]['compiler'],flush=True)
        rows.extend(sample)
    with (work/'audit.tsv').open('w') as f:
        writer=csv.DictWriter(f,fieldnames=list(rows[0]),delimiter='\t',lineterminator='\n')
        writer.writeheader()
        writer.writerows(rows)
    if changed:
        ledger.write_bytes((work/'audit.tsv').read_bytes())
        manifest.write_text(json.dumps(pins,indent=2)+'\n')
    return rows,{p:pins[p]['compiler'] for p in parts},changed

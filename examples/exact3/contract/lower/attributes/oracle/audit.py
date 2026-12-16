"""Retain each sample with its own compiler pin until the source or cases change."""
from pathlib import Path
import csv, hashlib, json, os, re
from mutate import names, program, sweep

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

def bundle(paths):
    return digest(json.dumps({p.relative_to(root.parent).as_posix():hashlib.sha256(p.read_bytes()).hexdigest()
                              for p in paths},sort_keys=True))

def inputs(deps,tests,parts):
    # The checked compiler commit is common to the Darwin and Linux builds.
    # Record the platform-specific executable SHA separately in evidence.
    scripts=[root/'check.sh',root/'sources.txt',*(
        root/'oracle'/f for f in ['check.py','deps.py','inputs.py','audit.py','mutate.py']),
        *(root.parent/'oracle'/f for f in ['groups.py','join.py','shared.py','cli.py','records.py',
                                           'parity_report.py','linked_style.py'])]
    common=dict(compiler=digest(os.environ['K_PIN']),scripts=bundle(scripts),
        base=bundle((root.parent/'vendor/base').rglob('*.lsrk')),
        vendor=bundle((root/'vendor').rglob('*.lsrk')),parent=digest(deps),
        shared=bundle([root/'shared.lsrk',root.parent/'types.lsrk',
                       *(root.parent/'shared').glob('*.lsrk')]))
    body='\n'.join((root/p).read_text() for p in parts)
    keys={}
    for p in parts:
        source=(root/p).read_text()
        # This includes indirect callers and their generated Rust vectors.
        joined,_=program(deps,body,tests,source,None)
        keys[p]=dict(**fingerprint(source,tests),**common,joined=digest(joined))
    return keys

def record(work,deps,tests,parts,force=()):
    old=json.loads(manifest.read_text())
    saved=read(ledger)
    keys=inputs(deps,tests,parts)
    assert set(force)<=set(parts)
    changed=[p for p in parts if old.get(p,{}).get('inputs')!=keys[p] or old[p]['compiler']!=os.environ['K_PIN']]
    if force: assert set(force)==set(changed),('stale samples',changed)
    fresh=sweep(work,deps,tests,changed) if changed else []
    rows=[]
    pins={}
    for p in parts:
        sample=[r for r in (fresh if p in changed else saved) if r['file']==p]
        expected=old[p]['count'] if p not in changed else len(sample)
        assert len(sample)==expected,p
        for r in sample:
            if r['result']=='refused': continue
            assert r['result']=='SURVIVED' and any(all(s[k]==r[k] for k in ('file','line','was','became'))
                and s['reason'].strip() for s in read(root/'mutation-survivors.tsv')),r
        sha=digest(json.dumps(sample,sort_keys=True))
        if p in changed:
            pins[p]=dict(inputs=keys[p],compiler=os.environ['K_PIN'],count=len(sample),audit=sha)
        else:
            assert old[p]['audit']==sha,p
            pins[p]=old[p]
        print('swept' if p in changed else 'retained',p,pins[p]['compiler'],flush=True)
        rows.extend(sample)
    with (work/'audit.tsv').open('w') as f:
        writer=csv.DictWriter(f,fieldnames=list(rows[0]),delimiter='\t',lineterminator='\n')
        writer.writeheader()
        writer.writerows(rows)
    (work/manifest.name).write_text(json.dumps(pins,indent=2)+'\n')
    return rows,{p:pins[p]['compiler'] for p in parts},changed

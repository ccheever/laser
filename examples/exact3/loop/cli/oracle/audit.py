import csv,hashlib,json,os
from pathlib import Path
from sweep import current,folder,sweep

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def dependencies():
    return {str(path):sha(path) for path in sorted(Path('vendor/base').rglob('*.lsrk'))}

def mutations():
    deps=folder/'dependencies.json'
    force=not deps.exists() or json.loads(deps.read_text())!=dependencies()
    results={}
    with Path('mutation-survivors.tsv').open() as f:
        reasons={(r['file'],r['line'],r['was'],r['became']):r['reason'] for r in csv.DictReader(f,delimiter='\t')}
    actual=set()
    for path in Path('order').read_text().splitlines()+['oracle/historical.lsrk']:
        name=Path(path).stem
        meta=folder/(name+'.json')
        tsv=folder/(name+'.tsv')
        if force or not meta.exists() or not tsv.exists() or not current(name,meta):
            sweep(name)
        report=json.loads(meta.read_text())
        assert current(name,meta) and report['results']==sha(tsv)
        with tsv.open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        assert rows and len(rows)==report['trials']
        assert all(r['result'] in ('SURVIVED','refused') for r in rows)
        accepted=[r for r in rows if r['result']=='SURVIVED']
        assert len(accepted)==report['survivors']
        for r in accepted:
            actual.add((r['file'],r['line'],r['was'],r['became']))
        results[name]=dict(seeded=len(rows),refused=len(rows)-len(accepted),
                           survivors=len(accepted),record=str(meta))
    if force: deps.write_text(json.dumps(dependencies(),indent=2)+'\n')
    assert actual==set(reasons) and all(s.strip() for s in reasons.values()),(actual-set(reasons),set(reasons)-actual)
    return results

def inventory(tree,run):
    cmd=['cargo','metadata','--offline','--locked','--no-deps','--format-version','1']
    packages=json.loads(next(l for l in run(cmd,tree).splitlines() if l.startswith('{')))['packages']
    with Path('coverage.csv').open() as f:
        rows=list(csv.DictReader(f))
    assert Path('vendor/unit_catalog.lsrk').read_bytes()==Path('../shared/unit_catalog.lsrk').read_bytes()
    assert Path('vendor/types.lsrk').read_bytes()==Path('../types.lsrk').read_bytes()
    assert len(rows)==len({r['rust_path'] for r in rows})==4
    sources={}
    for r in rows:
        p=tree/r['rust_path']
        assert int(r['rust_lines'])==len(p.read_bytes().splitlines())
        sources[r['rust_path']]=sha(p)
    return dict(command=' '.join(cmd),rust=sources,base=dependencies(),
        dependents=sorted(p['name'] for p in packages if any(d['name']=='exact-loop' for d in p['dependencies'])))

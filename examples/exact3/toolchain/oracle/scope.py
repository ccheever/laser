"""Check the shared ownership map and input inventory before harvesting."""
import csv
import hashlib
import re

def scope(root, tree):
    with (root/'oracle/inventory.csv').open(newline='') as f:
        rows=list(csv.DictReader(f))
    assigned={}
    groups={}
    with (root/'GROUPS.tsv').open(newline='') as f:
        for data in csv.DictReader(f,delimiter='\t'):
            name=data['group']
            assert re.fullmatch('[a-z0-9_]+',name) and name not in groups,name
            assert data['state'] in ('done','lead','open') and data['ready'] in ('yes','no')
            for predecessor in data['needs'].split(','):
                assert predecessor=='-' or predecessor in groups,predecessor
            groups[name]=0
            for path in data['paths'].split(','):
                assert path not in assigned,path
                assigned[path]=name
    actual={str(p.relative_to(tree)) for sub in ('src','tests')
            for p in (tree/'toolchain'/sub).rglob('*.rs')}
    assert actual==set(assigned)=={r['rust_path'] for r in rows}
    # Only the assigned group may claim a Rust file, including rung zero.
    by_path={row['rust_path']:row for row in rows}
    levels={str(i):dict(files=0,lines=0) for i in range(5)}
    claims={}
    columns='rust_path rust_lines kind status rung k_paths notes'.split()
    for owner in ['.']+list(groups):
        file=root/owner/'coverage.csv'
        with file.open(newline='') as f:
            ledger=csv.DictReader(f)
            assert ledger.fieldnames==columns,file
            for claim in ledger:
                path=claim['rust_path']
                assert path not in claims and path in assigned,path
                assert assigned[path]==owner,(path,owner,assigned[path])
                assert all(by_path[path][k]==claim[k] for k in ('kind','rust_lines')),path
                assert claim['rung'] in levels,path
                assert claim['notes'] and None not in claim,path
                if claim['rung']=='0':
                    assert claim['status']=='untouched' and not claim['k_paths'],path
                elif claim['kind']=='test':
                    assert claim['status']=='replayed',path
                else:
                    assert claim['status'] in ('partial','complete','adapter') and claim['k_paths'],path
                for k in claim['k_paths'].split():
                    assert (root/owner/k).is_file() or (root/k).is_file(),k
                claims[path]=claim['rung']
    assert claims.keys()==assigned.keys(),assigned.keys()-claims.keys()
    nsrc=nlines=0
    inputs=hashlib.sha256()
    for row in rows:
        path=row['rust_path']
        data=(tree/path).read_bytes()
        inputs.update(path.encode()+b'\0'+hashlib.sha256(data).digest())
        lines=len(data.splitlines())
        assert lines==int(row['rust_lines']),path
        groups[assigned[path]]+=lines
        if row['kind']=='src': nsrc+=1
        nlines+=lines
        level=levels[claims[path]]
        level['files']+=1
        level['lines']+=lines
    assert len(rows)==46 and nsrc==28 and nlines==25967
    assert hashlib.sha256((root/'types.lsrk').read_bytes()).hexdigest() in (root/'PLAN.md').read_text()
    return dict(files=len(rows),sources=nsrc,lines=nlines,groups=groups,coverage=levels,ledger_rows=len(claims),sha256=inputs.hexdigest())

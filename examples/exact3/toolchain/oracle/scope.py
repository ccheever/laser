"""Check the shared ownership map and input inventory before harvesting."""
import csv
import hashlib
import re

def scope(root, tree):
    with (root/'coverage.csv').open(newline='') as f:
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
        for k in row['k_paths'].split():
            assert (root/k).is_file(),k
    assert len(rows)==46 and nsrc==28 and nlines==25967
    assert hashlib.sha256((root/'types.lsrk').read_bytes()).hexdigest() in (root/'PLAN.md').read_text()
    return dict(files=len(rows),sources=nsrc,lines=nlines,groups=groups,sha256=inputs.hexdigest())

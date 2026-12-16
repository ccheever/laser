"""Check the shared ownership map and input inventory before harvesting."""
import csv
import hashlib
from pathlib import Path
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


# Shared modules run as part of the consuming group. Every nested report
# must match the same checkout, including its standalone K probe.
def check_shared(group, data):
    import json
    suites = {'payload': ('entries',), 'storage': ('places',),
              'catalog': ('signatures', 'verified'),
              'archive': ('parts',),
              'client': ('app',),
              'transport': ('commit', 'deadline', 'origin', 'archive', 'download', 'transfer'),
              'origin': ('prepared', 'sync', 'floor', 'chain', 'authenticated'),
              'publish': ('paths', 'checkpoint', 'pages', 'reader', 'durable', 'headlog', 'held', 'staged', 'signer', 'backup', 'trustledger')}
    root = group.parent
    for name in suites.get(group.name, ()):
        folder = root/'shared'/name
        raw = (folder/'evidence.json').read_bytes()
        if data.get(name+'_sha256') != hashlib.sha256(raw).hexdigest():
            raise ValueError(f'{group.name} missing or stale shared report for {name}')
        report = json.loads(raw)
        if not (report['passed'] and report['three_arm'] and report['wasm32']):
            raise ValueError(f'{name} missing shared target results')
        if any(report[k] != data[k] for k in ('compiler','rust','rustc','host')):
            raise ValueError(f'{name} used different tools')
        modules = report['modules']
        if not all(str(p.relative_to(root)) in modules for p in folder.glob('*.lsrk')):
            raise ValueError(f'{name} missing shared inputs')
        for path, digest in modules.items():
            if hashlib.sha256((root/path).read_bytes()).hexdigest() != digest:
                raise ValueError(f'{name} checked a different {path}')
            if path.endswith('/probe.lsrk') or path.startswith('publish/'):
                continue
            if data['modules'].get(Path(path).name) != digest:
                raise ValueError(f'{group.name} did not link the tested {path}')


def mirrored(row):
    return row['state']=='open' or (row['state']=='done' and row['group'] not in ('storage','rotation'))


def mirror_path(work, name):
    return work/'review'/name/'examples/exact3/toolchain'


def group_receipt(group, work):
    # Storage publishes its finished report in scratch, leaving the
    # checked-in receipt and the intermediate main.json untouched.
    if group.name == 'storage':
        return work/'storage/evidence.json'
    return group/'evidence.json'


def joined_receipt(root, work, row):
    """Only the owner writes group evidence. Keep differing reruns with the lead."""
    name=row['group']
    original=root/name/'evidence.json'
    group=mirror_path(work,name)/name if mirrored(row) else root/name
    fresh=group_receipt(group,work)
    if fresh==original:
        return original
    data=fresh.read_bytes()
    if name!='transport' and original.is_file() and original.read_bytes()==data:
        return original
    copy=root/'oracle/rechecks'/name/'evidence.json'
    copy.parent.mkdir(parents=True,exist_ok=True)
    copy.write_bytes(data)
    if name=='transport':
        # Controls run in the disposable group before the seed driver computes
        # its input key. Retain those exact bytes for an independent review.
        for filename in ('impact.json','seed-receipt.json'):
            (copy.parent/filename).write_bytes((fresh.parent/'oracle'/filename).read_bytes())
    return copy


def check_receipt(group, before, compiler, rust, expected, receipt=None):
    """A successful child must have repeated its own differential and fault tests."""
    import json
    file=receipt if receipt is not None else group/'evidence.json'
    if file.stat().st_mtime_ns==before:
        raise ValueError(f'{group.name} check left stale evidence')
    data=json.loads(file.read_bytes())
    if data['passed'] is not True:
        raise ValueError(f'{group.name} failed')
    check_differential(group, data, compiler, rust, expected)
    return hashlib.sha256(file.read_bytes()).hexdigest()


def check_differential(group, data, compiler, rust, expected):
    # A failed integration may have a complete differential. Never turn
    # that into a passing check_receipt or a successful group exit.
    if (data['compiler'],data['rust'])!=(compiler,rust) or not data['rustc']:
        raise ValueError(f'{group.name} used different tools')
    check_shared(group, data)
    two=data['rungs']['2']
    if not two['three_arm'] or two['wasm32']!=two['three_arm']:
        raise ValueError(f'{group.name} incomplete replay')
    if group.name=='rotation':
        faults=[c for c in two['commands'] if 'failed_assertion' in c]
        if len(faults)!=two['refused'] or two['stock']['passed']!=two['overlay']['passed']:
            raise ValueError('rotation control or overlay mismatch')
    else:
        faults=[c for c in two['commands'] if c.get('expected') and c['exit']]
        if (len(faults)!=expected or expected!=two.get('mutations_refused',two.get('refused'))
                or two['vectors']!=two['three_arm'] or not two['private_tests']):
            raise ValueError(f'{group.name} skipped cases or seeds')
        if not two['generated'] or any(row['ok']+row.get('refused',row.get('with_withdrawal',0))<1_000_000
                                       for row in two['generated']):
            raise ValueError(f'{group.name} short generated comparison')
    if not faults:
        raise ValueError(f'{group.name} no mutation refused')


def seam_table(root):
    """Rank by distinct pinned files. Several seams can affect the same file."""
    with (root/'oracle/inventory.csv').open(newline='') as stream:
        lines={r['rust_path']:int(r['rust_lines']) for r in csv.DictReader(stream) if r['kind']=='src'}
    seen=set()
    waiting=set()
    previous=sum(lines.values())
    with (root/'SEAMS.tsv').open(newline='') as stream:
        table=csv.DictReader(stream,delimiter='\t')
        assert table.fieldnames==['seam','kind','rows waiting','lines waiting','state']
        for row in table:
            paths=row['rows waiting'].split(',')
            assert paths==sorted(set(paths)) and set(paths)<=lines.keys(),row
            assert row['seam'] and row['seam'] not in seen,row
            assert row['kind'] in ('storage','payload','map','object','callback'),row
            assert row['state'] in ('open','published','adopted'),row
            size=sum(lines[p] for p in paths)
            assert size==int(row['lines waiting']) and size<=previous,row
            previous=size
            seen.add(row['seam'])
            waiting.update(paths)
    assert waiting==lines.keys(),lines.keys()-waiting
    return len(seen)


def published(root):
    """A shared module without a production caller still owes both test targets."""
    with (root/'SEAMS.tsv').open(newline='') as f:
        names={r['seam'] for r in csv.DictReader(f,delimiter='\t') if r['state']=='published'}
    with (root/'shared/published.tsv').open(newline='') as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    assert len(rows)==len(names) and {r['seam'] for r in rows}==names
    # Storage consumes these two but runs only the places probe itself.
    # Keep exercising the other two suites until its check takes them over.
    for suite in sorted({r['suite'] for r in rows} | {'complete', 'parent'}):
        assert re.fullmatch('[a-z_]+',suite)
        yield root/'shared'/suite


def published_receipt(folder, linked):
    import json
    data=(folder/'evidence.json').read_bytes()
    report=json.loads(data)
    assert report['passed'] and report['three_arm'] and report['wasm32'],folder
    assert all(report[k]==linked[k] for k in ('compiler','rust','rustc','host')),folder
    root=folder.parent.parent
    assert all(str(p.relative_to(root)) in report['modules'] for p in folder.glob('*.lsrk')),folder
    for name,digest in report['modules'].items():
        assert digest==hashlib.sha256((root/name).read_bytes()).hexdigest(),name
    return hashlib.sha256(data).hexdigest()

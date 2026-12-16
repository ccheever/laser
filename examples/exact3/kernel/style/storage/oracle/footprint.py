"""Bind the sweep inventory to its sources, joins, driver and fixtures."""
import csv
import hashlib
import os
import json
from pathlib import Path

here = Path('storage')
directory=here/'oracle'


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def footprint():
    modules=[here/name for name in (here/'SOURCES.txt').read_text().splitlines()]
    with (directory/'sweeps.tsv').open() as stream:
        sweeps=list(csv.DictReader(stream,delimiter='\t'))
    assert [r['file'] for r in sweeps]==[p.name for p in modules]
    for row,path in zip(sweeps,modules):
        assert digest(path)==row['sha256'],path
        assert int(row['seeded'])==int(row['refused'])+int(row['survived'])
        assert int(row['survived'])==int(row['equivalent'])+int(row['refused_after_new_tests'])
        assert int(row['timeout'])==0 and row['compiler']==os.environ['K_PIN']
    sources=[*modules,here/'SOURCES.txt',here/'mutation-survivors.tsv',
             Path('shared/linked/relative.lsrk'),Path('oracle/focus.py'),
             Path('style_viewport.lsrk'),Path('shared/types.lsrk'),Path('shared/props.lsrk')]
    from run import providers
    sources.extend(Path(name+'.lsrk') for name in providers)
    sources.extend(directory/name for name in (
        'run.py','fast.py','driver.py','contract.lsrk','file.lsrk','diagnostic.lsrk','typed.lsrk','resolved.lsrk','replay.lsrk','retained.lsrk',
        'sweeps.tsv','vectors.txt','mutations.tsv','second.txt','audit.tsv'))
    sources.extend(Path('oracle')/name for name in ('check.py','test_report.py','shared.py'))
    files={str(path):digest(path) for path in sources}
    vendor=hashlib.sha256()
    for path in sorted(Path('vendor').rglob('*')):
        if path.is_file():
            vendor.update((str(path)+' '+digest(path)+'\n').encode())
    return dict(files=files,vendor_sha256=vendor.hexdigest())


def verify():
    path=directory/'sweep-inputs.json'
    expected=json.loads(path.read_text())
    actual=footprint()
    if expected!=actual:
        changed=[key for key,v in actual['files'].items() if expected['files'].get(key)!=v]
        raise ValueError(f'Check sweep applicability after changes to {changed or "the join or vendor files"}')
    return digest(path)


if __name__=='__main__':
    print(json.dumps(footprint(),indent=2))

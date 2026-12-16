"""Content keys for the program and oracle a mutation actually exercises."""
import hashlib,os
from pathlib import Path
from mutate import subset


def digest(parts):
    key=hashlib.sha256()
    for item in parts:
        key.update(len(item).to_bytes(8,'little'))
        key.update(item)
    return key.hexdigest()


def inputs(name,legacy=False):
    web=Path(os.environ['WEB_SHARED'])
    program=subset(name).encode()
    files=[Path('oracle')/file for file in ['mutate.py','outcome.py','replay.py','esm.py','entry.py']]
    files+=sorted(Path('vendor').rglob('*.lsrk'))
    files.extend([web/'types.lsrk',web/'shared/file_map.lsrk',Path('order'),Path(name)])
    if not legacy:
        files+=[Path('oracle')/file for file in ['fast.py','million.py','assemble.py','generated.rs',
            'limits.py','limits.rs','ignored.tsv','adapter/diagnostic.rs']]
        files.extend([web/'oracle/join.py',web/'oracle/owners.py'])
        for group in ['facts','sanitize','shared']:
            files.extend(sorted((web/group).rglob('*.lsrk')))
        files.extend(Path(path) for path in Path('order').read_text().splitlines())
    return dict(compiler=os.environ['K_PIN'],rust=os.environ['EXACT3_PIN'],
        replay=hashlib.sha256(program).hexdigest(),implementation=hashlib.sha256(Path(name).read_bytes()).hexdigest(),
        dependencies=digest(f.read_bytes() for f in files))

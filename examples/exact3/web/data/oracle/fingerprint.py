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


def inputs(name,legacy=False,fast_only=False):
    web=Path(os.environ['WEB_SHARED'])
    program=subset(name).encode()
    files=[Path('oracle')/file for file in ['mutate.py','outcome.py','replay.py','esm.py','entry.py']]
    files+=sorted(Path('vendor').rglob('*.lsrk'))
    files.extend([web/'types.lsrk',web/'shared/file_map.lsrk',Path('order'),Path(name)])
    files.append(web.parent/'diag/shared/diagnostic.lsrk')
    if not legacy:
        files.append(Path('oracle/fast.py'))
    key=dict(compiler=os.environ['K_PIN'],rust=os.environ['EXACT3_PIN'],
        replay=hashlib.sha256(program).hexdigest(),implementation=hashlib.sha256(Path(name).read_bytes()).hexdigest(),
        dependencies=digest(f.read_bytes() for f in files))
    if not legacy and not fast_only:
        import assemble,tempfile
        scripts=[Path('oracle')/file for file in ['million.py','assemble.py','generated.rs',
            'limits.py','limits.rs','ignored.tsv','adapter/diagnostic.rs','adapter/limits.rs']]
        scripts.extend([web/'oracle/join.py',web/'oracle/owners.py'])
        with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as temp:
            # Hash what the lead joins, including transitive side modules.
            # Unrelated web groups are edited frequently during a sweep.
            root=assemble.stage(Path(temp),{}).parent
            program=sorted(root.glob('*.lsrk'))
            key['generated']=digest(f.read_bytes() for f in scripts+program)
    return key


def recorded_inputs(name,record):
    fast_only=(record.get('generated_runs')==1 and
               all(row['result']=='refused' and not row.get('generated') for row in record['rows']))
    return inputs(name,record.get('legacy',False),fast_only)

"""Exercise cache rejection without seeding extra compiler jobs."""
from pathlib import Path
import json, os, shutil, tempfile
from sweeps import cached, db, inputs

here=Path.cwd()
name='resident.lsrk'
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
    work=Path(tmp)
    shutil.copytree('vendor',work/'vendor')
    (work/'oracle').mkdir()
    for f in [Path(name),Path('modules'),*Path('oracle').glob('*.py'),
              *Path('oracle').glob('*.jsonl'),Path('oracle/km.sh'),Path('oracle/wasm.js')]:
        shutil.copyfile(f,work/f)
    shutil.copyfile(Path(os.environ['EC_DIR'])/'replay.lsrk',work/'replay.lsrk')
    os.environ['EC_DIR']=tmp
    os.chdir(work)
    db.write_text(json.dumps({name:inputs(name)}))
    assert cached(name)
    pin=os.environ['K_PIN']
    os.environ['K_PIN']='different-'+pin
    assert not cached(name)
    os.environ['K_PIN']=pin
    for rel in [name,'vendor/base/text.lsrk','vendor/scene/snapshot.lsrk',
                'oracle/replay.py','oracle/faults.py','oracle/wasm.js','oracle/host.jsonl','oracle/vectors.jsonl']:
        p=Path(rel)
        data=p.read_bytes()
        p.write_bytes(data+b'\n')
        assert not cached(name), rel
        p.write_bytes(data)
    assert cached(name)
    p=Path('replay.lsrk')
    p.write_text(p.read_text().replace('size: 16385, alignment: 4096','size: 16386, alignment: 4096'))
    assert not cached(name)
    os.chdir(here)
print('Cache rejected compiler, module, dependency, runner, vector and rendered-test edits')

"""A mutation transcript is reusable only with all inputs it exercised."""
import hashlib,os
from pathlib import Path

def digest(directory,private):
    h=hashlib.sha256()
    def add(key,data):
        h.update(key.encode()+b'\0'+len(data).to_bytes(8,'big')+data)
    add('compiler',os.environ['K_PIN'].encode())
    add('private',private.encode())
    for name in Path('order').read_text().splitlines():
        add(name,Path(name).read_bytes())
    paths=[p for root in ('vendor','oracle/vendor') for p in Path(root).rglob('*') if p.is_file()]
    paths.extend(Path('oracle').glob('*.jsonl'))
    paths.extend(map(Path,['oracle/fields.tsv','oracle/wasm.mjs','oracle/audit.py',
                          'oracle/pressure.py','oracle/stage.py','order','round2.order']))
    for p in sorted(paths): add(str(p),p.read_bytes())
    for p in sorted(directory.glob('*.lsrk')):
        if p.name in ('walk.lsrk','versions.lsrk','plan_view.lsrk','policy.lsrk','types.lsrk'):
            add('stage/'+p.name,p.read_bytes())
    return h.hexdigest()

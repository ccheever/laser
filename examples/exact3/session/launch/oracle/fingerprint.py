"""Bind the sample to its exact test program, imports, vectors and compiler."""
from pathlib import Path
import hashlib
import json
import os
import sys

manifest=Path('oracle/sweep-inputs.json')


def key(name):
    from sweep import program
    h=hashlib.sha256()
    def put(label,data):
        h.update(label.encode()+b'\0')
        h.update(len(data).to_bytes(8,'big'))
        h.update(data)
    pin=os.environ['K_PIN']
    put('pin',pin.encode())
    put(name,Path(name).read_bytes())
    put('rendered',program(Path(name).stem).encode())
    for path in [Path('../types.lsrk'),Path('oracle/vectors.jsonl'),
                 *[Path('oracle')/f for f in ('sweep.py','sweep.sh','wasm.js','render.py',
                     'replay_result.py','build_source.py')],
                 *sorted(p for p in Path('vendor').rglob('*') if p.is_file())]:
        put(str(path),path.read_bytes())
    return dict(pin=pin,inputs_sha256=h.hexdigest())


if __name__=='__main__':
    recorded=json.loads(manifest.read_text()) if manifest.exists() else {}
    for feature in sys.argv[1:]:
        name=Path(feature).stem+'.lsrk'
        recorded[name]=key(name)
    manifest.write_text(json.dumps(recorded,indent=2,sort_keys=True)+'\n')

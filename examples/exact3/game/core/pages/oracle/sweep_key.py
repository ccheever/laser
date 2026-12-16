"""Name a sample by the exact compiler, source, prelude, replay and vectors."""
from pathlib import Path
import hashlib,json,os,sys

def key(group,section):
    files={'join','oracle/faults.py','oracle/join_sources.py','oracle/sweep.sh'}
    if section=='store':
        files.update('oracle/'+f for f in ('store.lsrk','store.py','store.txt','store_vectors.lsrk','store_limits.lsrk','parity.py'))
    else:
        files.update((group/'join').read_text().split())
        files.update('oracle/'+f for f in ('generate.py','vectors.lsrk','registration.txt','maps.bin','index.bin','order.bin',
                                           'replay.lsrk','map_replay.lsrk','edges.lsrk','order.lsrk','boundaries.lsrk'))
        if section in ('cells','keycells'):
            files.add('oracle/'+('cell' if section=='cells' else 'key')+'_wasm.mjs')
    files.add('../base/join')
    files.update('../'+f for f in (group.parent/'base/join').read_text().split())
    digest=lambda data:hashlib.sha256(data).hexdigest()
    inputs={name:digest((group/name).read_bytes()) for name in sorted(files)}
    inputs.update(section=section,compiler=os.environ['K_PIN'],binary=digest(Path(os.environ['LASER']).read_bytes()))
    return digest(json.dumps(inputs,sort_keys=True,separators=(',',':')).encode())

if __name__=='__main__':
    print(key(Path(sys.argv[1]).resolve(),sys.argv[2]))

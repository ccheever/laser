"""Content keys for sampled and explicitly seeded mutation results."""
from functools import lru_cache
from pathlib import Path
import hashlib,json,os,tempfile
import replay,siblings

def digest(data):
    return hashlib.sha256(data).hexdigest()

def key(record):
    return digest(json.dumps(record,sort_keys=True,separators=(',',':')).encode())

@lru_cache(maxsize=1)
def common():
    # Stage in an empty folder. Hash the exact peer definitions handed
    # to the compiler, including the subsets extracted by siblings.py.
    parent=Path(os.environ.get('WEB_PARENT','..')).resolve()
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
        siblings.stage(parent,Path(tmp))
        peers={p.name:digest(p.read_bytes()) for p in sorted(Path(tmp).glob('*.lsrk'))}
    peers['types.lsrk']=digest((parent/'types.lsrk').read_bytes())
    return dict(compiler_pin=os.environ['K_PIN'],peers=peers,
                vendor={str(p):digest(p.read_bytes()) for p in sorted(Path('vendor').rglob('*.lsrk'))})

def inputs(file):
    return dict(implementation=digest(file.read_bytes()),tests=digest(replay.tests(file).encode()))

def sample():
    files=['check.sh']+['oracle/'+n for n in ('mutant.sh','audit.sh','check.py','siblings.py','replay.py','entries.py')]
    return dict(**common(),scripts={p:digest(Path(p).read_bytes()) for p in files},
                implementation={p.name:digest(p.read_bytes()) for p in sorted(Path('.').glob('*.lsrk'))},
                full_replay=digest(replay.tests().encode()))

def active(file,manifest):
    return key(dict(inputs=inputs(file),manifest=manifest))

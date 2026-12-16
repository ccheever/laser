"""Hash each implementation and the actual test functions and vectors selected for it."""
from hashlib import sha256
from pathlib import Path
import re
from mutant import program,policies

def fingerprint(file):
    h=sha256()
    # The implementation includes private K helpers even if the replay
    # does not yet reach them. Every selected vector occurs in pc_chunk_*.
    for p in (file,'oracle/mutant.py'):
        h.update(Path(p).read_bytes())
    for policy in policies(file):
        source=program(file,policy)
        h.update(str(policy).encode())
        for chunk in re.split(r'(?m)(?=^(?:pub )?fn )',source):
            name=re.match(r'(?:pub )?fn (\w+)\(',chunk)
            if name and (name[1].startswith('pc_chunk_') or name[1]=='pc_trial' or
                         any(('fn '+name[1]+'(') in code for code in helpers())):
                h.update(chunk.strip().encode())
    return h.hexdigest()

from functools import lru_cache
@lru_cache(None)
def helpers():
    return [Path('oracle/'+p+'.lsrk').read_text() for p in ('shapes','replay','boundaries')]

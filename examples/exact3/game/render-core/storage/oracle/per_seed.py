"""Fingerprint the reachable code, fixed vectors and runner used by each seed."""
import hashlib
from pathlib import Path
from sweep import affected,functions

here=Path(__file__).resolve().parent

def cases(work,compiler,edits):
    from refresh import original
    full=(work/'tests.lsrk').read_text()
    base=(work/'original-tests.lsrk').read_text()
    prod=(work/'storage.lsrk').read_text()
    parts=functions(prod)
    unchanged=set()
    for name in original:
        unchanged.update(functions(Path(name+'.lsrk').read_text()))
    h=hashlib.sha256(compiler.encode())
    for name in ('seeds.py','sweep.py','wasm.js','per_seed.py'):
        h.update((here/name).read_bytes())
    for label,before,after in edits:
        assert prod.count(before)==1,label
        fn,=[k for k,v in parts.items() if before in v]
        suite=affected(base if fn in unchanged else full,[fn])
        digest=h.copy()
        digest.update(repr((label,before,after)).encode())
        digest.update(suite.encode())
        yield label,before,after,suite,digest.hexdigest()

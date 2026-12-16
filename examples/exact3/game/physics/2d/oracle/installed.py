"""Check the actual Rust modules after applying the adapter in scratch."""
from pathlib import Path
import hashlib,json,re

def inventory(src):
    modules={}
    for p in sorted(src.rglob('*.rs')):
        calls=sorted(re.findall(r'\bp2_(\w+)\(',p.read_text()))
        if calls:
            modules[str(p.relative_to(src))]=dict(calls=calls,sha256=hashlib.sha256(p.read_bytes()).hexdigest())
    return modules

def verify(src):
    expected=json.loads(Path('oracle/installed.json').read_text())
    actual=inventory(src)
    for file in sorted(set(expected)|set(actual)):
        assert actual.get(file)==expected.get(file),('adapter changed or bypassed',file)
    return sorted({op for m in actual.values() for op in m['calls']})

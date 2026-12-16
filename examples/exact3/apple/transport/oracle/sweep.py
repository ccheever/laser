"""Inputs to a replay and selection of a single file's Wasm checks."""
import hashlib
import re
from pathlib import Path


def focus(path, tests):
    # Preserve helpers, including callers of implementation functions such
    # as dev_case. Select tests by the same names in the unchanged program.
    names = set(re.findall(r'^(?:pub )?(?:fn|owner) (\w+)', Path(path).read_text(), re.M))
    parts = re.split(r'(?=^(?:pub )?fn \w+\()', tests, flags=re.M)
    def touches(body):
        return not names.isdisjoint(re.findall(r'\b\w+\b', body))
    for _ in range(len(parts)):
        before = len(names)
        for body in parts:
            m = re.match(r'fn (\w+)', body)
            if m and touches(body):
                names.add(m[1])
        if len(names) == before:
            break
    result = ''.join(body for body in parts if not body.startswith('pub fn test_') or touches(body))
    if 'pub fn test_' not in result:
        raise ValueError('no focused test for '+path)
    return result


def inputs():
    paths = [Path('check.sh'), Path('oracle/check.py'), Path('oracle/sweep.py'),
             Path('oracle/wasm.js'), Path('oracle/vectors')]
    paths += sorted(Path('.').glob('*.lsrk'))
    paths += sorted(Path('oracle').glob('*.lsrk'))
    paths += sorted(p for p in Path('vendor').rglob('*') if p.is_file())
    return {str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in paths}


def fingerprint(compiler, hashes):
    import json
    return hashlib.sha256(json.dumps([compiler, hashes], sort_keys=True).encode()).hexdigest()

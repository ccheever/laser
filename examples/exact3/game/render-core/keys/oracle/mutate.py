"""Replay every test reaching the named source in a Lean Wasm development build."""
from pathlib import Path
import os
import re
import sys
import subprocess
import tempfile

root = Path.cwd()
sys.path.insert(0,str(root/'oracle'))
from keys_group import source

work = Path(sys.argv[1])
unit = (work/'unit.lsrk').read_text()
suite = (work/'tests.lsrk').read_text()
assert suite.startswith(unit)
from edges import edges
suite += edges(root/'keys')
program = source(root/'keys')+suite[len(unit):]

def declarations(text):
    # This join has one top-level declaration per unindented header.
    headers = list(re.finditer(r'^(?:@export_abi\n)?(?:pub )?(?:fn|record|const|sum) (\w+)',text,re.M))
    return {h[1]:text[h.start():headers[i+1].start() if i+1<len(headers) else len(text)]
            for i,h in enumerate(headers)}

def reaching(filename):
    # Discover dependencies on the original so no mutant can select its own tests.
    original = declarations(suite)
    changed = declarations((root/'keys'/filename).read_text())
    graph = {key:set(re.findall(r'\b\w+\b',body)) & original.keys() for key,body in original.items()}
    keep = set()
    for name in graph:
        if not name.startswith('test_rc_'): continue
        pending,seen = {name},set()
        while pending:
            fn = pending.pop()
            seen.add(fn)
            pending.update(graph[fn]-seen)
        if seen.intersection(changed): keep.update(seen)
    assert any(fn.startswith('test_rc_') for fn in keep)
    actual = declarations(program)
    assert original.keys()==actual.keys()
    return '\n'.join(actual[name] for name in original if name in keep)

with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as d:
    (Path(d)/'tests.lsrk').write_text(reaching(sys.argv[2]) if len(sys.argv)>2 else program)
    subprocess.run([os.environ['LASER'],'build','tests.lsrk','--lean','--target=wasm32','-o','tests.wasm'],cwd=d,check=True)
    subprocess.run(['node',root/'oracle/schedule/wasm.js'],cwd=d,check=True,timeout=30)

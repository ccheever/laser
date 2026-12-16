"""Reuse the base refusal set while the complete test program and tools match."""
import ast
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

here = Path(__file__).resolve().parent
script = here / 'mutate.py'


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def encode(data):
    return json.dumps(data, sort_keys=True, indent=2).encode() + b'\n'


def inputs():
    tools = [Path(shutil.which(os.environ[k])) for k in ('LASER', 'LASER_LEAN_CHECK')]
    pair = [digest(tool) for tool in tools]
    if pair != Path('compiler-pair').read_text().splitlines():
        raise ValueError('Compiler pair changed during base sweep')
    source = Path('tests.lsrk')
    if re.search(r'^from "', source.read_text(), re.M):
        raise ValueError('Expected the complete single-file base test program')
    files = [source, script, here/'small.py', Path(__file__), Path('compiler-pin'), Path('compiler-pair')]
    return {f.name: digest(f) for f in files}


def edits():
    node, = [s for s in ast.parse(script.read_text()).body if isinstance(s, ast.Assign)
             and isinstance(s.targets[0], ast.Name) and s.targets[0].id == 'edits']
    attempts = ast.literal_eval(node.value)
    if not 0 < len(attempts) <= 40 or len({a[0] for a in attempts}) != len(attempts):
        raise ValueError('Invalid base mutation sample')
    return attempts


def check_refusals(lines):
    if set(lines) != {name for name, _, _ in edits()}:
        raise ValueError('Incomplete base fault results')
    for name, failures in lines.items():
        if not failures or any(not re.match(r'^  FAIL test_gc_\w+:', line) for line in failures):
            raise ValueError(f'Invalid failure evidence for {name}')


def record(material, path):
    source = Path('tests.lsrk').read_text()
    results = {}
    for name, old, new in edits():
        if source.count(old) != 1 or Path(name + '.lsrk').read_text() != source.replace(old, new):
            raise ValueError(f'Unexpected base edit for {name}')
        results[name] = [line for line in Path(name + '.log').read_text().splitlines()
                         if line.startswith('  FAIL test_gc_')]
    check_refusals(results)
    if inputs() != material:
        raise ValueError('Base sweep inputs changed')
    checksum = hashlib.sha256(encode([material, results])).hexdigest()
    data = dict(inputs=material, refused=results, sha256=checksum)
    with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as out:
        out.write(encode(data))
    Path(out.name).replace(path)


def location(material):
    root = Path(os.environ['LASER_CACHE_DIR']) / 'core-base-sweeps'
    root.mkdir(exist_ok=True)
    return root / (hashlib.sha256(encode(material)).hexdigest() + '.json')


def main():
    material = inputs()
    path = location(material)
    if not path.is_file() or os.environ.get('GC_BASE_RESWEEP') == '1':
        subprocess.run([sys.executable, script], check=True, stdout=sys.stderr)
        record(material, path)
    receipt = json.loads(path.read_bytes())
    lines = receipt['refused']
    if receipt['inputs'] != material or receipt['sha256'] != hashlib.sha256(
            encode([material, lines])).hexdigest():
        raise ValueError(f'Invalid base sweep receipt {path}')
    check_refusals(lines)
    Path('base-sweep.json').write_bytes(encode(receipt))
    print(f'rejected {len(lines)} mutations')


if __name__ == '__main__':
    main()

"""Keep historical sweep pins intact and verify the current replay inputs."""
from pathlib import Path
import csv, hashlib, json, sys
from collections import Counter

def digest(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def inventory():
    pins = Path('oracle/kmutate-pins.tsv')
    results = Path('oracle/kmutate.tsv')
    files = set(Path('.').glob('*.lsrk'))
    counts = Counter(r['file'] for r in csv.DictReader(results.open(), delimiter='\t'))
    for row in csv.DictReader(pins.open(), delimiter='\t'):
        file = Path(row['file'])
        files.remove(file)
        if digest(file) != row['k_sha256'] or counts.pop(file.name, 0) != int(row['seeded']):
            raise SystemExit(f'sweep source/count mismatch for {file}')
    if files or counts:
        raise SystemExit(f'sweep inventory mismatch {files} {counts}')
    paths = {Path('mutation-survivors.tsv'), pins, results}
    for pattern in ('*.lsrk', 'vendor/**/*', 'oracle/adapter/*.rs'):
        paths.update(p for p in Path('.').glob(pattern) if p.is_file())
    paths.update(Path('oracle') / name for name in (
        'order', 'vectors.txt', 'private.lsrk', 'wasm.js', 'focus.py', 'replay.py',
        'mutations', 'required.py', 'calls.txt', 'boundary.rs', 'probe.py', 'run.py'))
    return {str(p):digest(p) for p in sorted(paths)}

def verify_inputs(pin):
    file = Path('oracle/replay-inputs.json')
    expected = json.loads(file.read_text())
    actual = inventory()
    changed = sorted(k for k in actual.keys() | expected['files'].keys()
                     if actual.get(k) != expected['files'].get(k))
    if changed or pin != expected['compiler_pin']:
        raise SystemExit(f'replay inputs changed for compiler {pin}: {changed}')
    return digest(file)

if __name__ == '__main__':
    if len(sys.argv) != 3 or sys.argv[1] != '--record':
        raise SystemExit('usage: python3 oracle/inputs.py --record COMPILER_PIN')
    Path('oracle/replay-inputs.json').write_text(json.dumps(dict(
        compiler_pin=sys.argv[2], files=inventory()), sort_keys=True, indent=2)+'\n')

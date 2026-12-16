"""Identity of a new sweep, including the independent full replay stage."""
from pathlib import Path
import hashlib, json, os
from join import modules


def fingerprint():
    # Keys name each file relative to the group, so the identity is the
    # same in every checkout; the shared modules may be staged elsewhere.
    files = {str(f): f for f in [*Path('.').glob('*.lsrk'), Path('../types.lsrk'),
             *Path('vendor').rglob('*.lsrk'), *Path('repro').glob('*.lsrk')]}
    files.update(('../shared/' + name, path) for name, path in modules().items())
    files.update((str(Path('oracle') / f), Path('oracle') / f) for f in (
        'sweep.py', 'mutate.py', 'laser_test.py', 'join.py', 'replay.py',
        'replay.lsrk', 'vectors.json', 'wasm.js', 'sweep_inputs.py'))
    hashes = {key: hashlib.sha256(f.read_bytes()).hexdigest() for key, f in files.items()}
    hashes['compiler'] = os.environ['LASER_PIN']
    return hashlib.sha256(json.dumps(hashes, sort_keys=True).encode()).hexdigest()


def verify():
    report = json.loads(Path('mutations.json').read_text())
    current = fingerprint()
    assert set(report['files']) == {p.name for p in Path('.').glob('*.lsrk')}
    verified = []
    for name, row in report['files'].items():
        assert row['source_sha256'] == hashlib.sha256(Path(name).read_bytes()).hexdigest(), name
        if 'inputs_sha256' in row:
            assert row['compiler'] == os.environ['LASER_PIN'] and row['inputs_sha256'] == current, name
            verified.append(name)
    assert set(report['updated']) <= set(verified)
    print('Verified sweep inputs', verified, 'Other files retain historical sweep data.')
    return dict(inputs_sha256=current, verified=verified)

"""Content addresses for kmutate runs. Never promote an archived run by relabeling it."""
import csv
import hashlib
import json
import os
from pathlib import Path

INDEX = Path('oracle/mutation-inputs.json')
PINS = Path('oracle/mutation-pins.tsv')


def sha(data):
    return hashlib.sha256(data).hexdigest()


def digest(value):
    return sha(json.dumps(value, sort_keys=True, separators=(',', ':')).encode())


def inputs(root, mode):
    files = {'check.sh', 'oracle/mutate.sh', 'order', 'types.lsrk'}
    files.update(str(p.relative_to(root)) for p in (root / 'vendor').rglob('*') if p.is_file())
    if mode == 'owner':
        files.update(['owner.lsrk', 'storage.lsrk', 'scene_bridge.lsrk', 'native/packet.lsrk',
                      'oracle/owner.rs', 'oracle/budget.rs', 'oracle/runtime.tsv'])
    else:
        files.update(['build.lsrk', 'export.lsrk', 'oracle/build.py', 'oracle/build.tsv',
                      'oracle/build_cases.lsrk', 'oracle/exports.tsv', 'oracle/wasm.js'])
        if mode != 'generation':
            files.update(['wide.lsrk', 'oracle/wide_cases.lsrk'])
        if mode in ('sample', 'storage'):
            files.update((root / 'order').read_text().splitlines())
            files.update(['oracle/storage_cases.lsrk', 'oracle/private.lsrk',
                          'oracle/runtime.py', 'oracle/runtime.tsv'])
    result = {file: sha((root / file).read_bytes()) for file in sorted(files)}
    # This prefix is the complete driver executed by mutation workers.
    driver = (root / 'oracle/check.py').read_bytes()
    end = b"if mode=='owner': sys.exit()" if mode == 'owner' else b'    replay()\n    sys.exit()'
    result['oracle/check.py#through-' + mode] = sha(driver[:driver.index(end)+len(end)])
    return result


def mode_for(src):
    return {'owner.lsrk': 'owner', 'storage.lsrk': 'storage', 'wide.lsrk': 'wide',
            'export.lsrk': 'generation', 'build.lsrk': 'generation'}.get(src, 'sample')


def address(pin, files):
    fields = {k: pin[k] for k in ('file', 'compiler', 'sha256', 'report')}
    assert files[pin['file']] == pin['sha256']
    return digest(dict(**fields, mode=mode_for(pin['file']), inputs=files))


def verify(pins):
    index = json.loads(INDEX.read_text())
    live = {}
    current = []
    for name, pin in pins.items():
        mode = mode_for(name)
        if mode not in live:
            live[mode] = inputs(Path('.'), mode)
            # Fail closed if a test, vector or any vendor byte has changed
            # since recording this inventory, including additions/deletions.
            assert digest(live[mode]) == index['inventory'][mode], ('changed mutation inputs', mode)
        files = index['runs'][pin['compiler']][mode]
        assert address(pin, files) == pin['input_sha256'], name
        if pin['compiler'] == os.environ['K_PIN'] and files == live[mode]:
            current.append(name)
    return sorted(current)


def record(archive, compiler):
    """Explicit maintenance command. The old tree is an extracted git archive."""
    with PINS.open() as f:
        pins = list(csv.DictReader(f, delimiter='\t'))
    index = dict(inventory={}, runs={})
    for pin in pins:
        src = pin['file']
        mode = mode_for(src)
        root = archive if pin['compiler'] == compiler else Path('.')
        assert root == archive or pin['compiler'] == os.environ['K_PIN']
        assert sha((root / 'oracle' / (src+'.tsv')).read_bytes()) == pin['report']
        files = inputs(root, mode)
        index['inventory'][mode] = digest(inputs(Path('.'), mode))
        index['runs'].setdefault(pin['compiler'], {})[mode] = files
        pin['input_sha256'] = address(pin, files)
    INDEX.write_text(json.dumps(index, sort_keys=True, indent=2)+'\n')
    with PINS.open('w') as f:
        w = csv.DictWriter(f, pins[0].keys(), delimiter='\t', lineterminator='\n')
        w.writeheader()
        w.writerows(pins)


if __name__ == '__main__':
    import sys
    record(Path(sys.argv[1]), sys.argv[2])

"""The inputs a kmutate result was computed on, as one hash.

A recorded sweep of FILE holds while the compiler pin, FILE and every file
its mutation command reads are unchanged: the K and vendored K the group
joins, its vectors and tests, the generator for the engine group, and the
scripts that drive it. Usage: sweep_hash.py FILE GROUP prints JSON.
"""
import hashlib, json, os, sys
from pathlib import Path
from sources import sections

SCRIPTS = ['oracle/mutate.py', 'oracle/sources.py', 'oracle/sweep.sh', 'oracle/sweep_hash.py']


def inputs(group, root=Path('.')):
    files = {
        'work': ['lib', 'oracle/work', 'oracle/counts'],
        'refusal': sections['refusal'] + ['oracle/format', 'oracle/errors'],
        'cli': sections['cli'] + ['oracle/guest_cases', 'oracle/cli_cases', 'oracle/publication', 'oracle/diagnostics'],
        'guest': sections['guest'] + ['oracle/guest_cases', 'oracle/publication'],
    }
    files['vm'] = sections['interp'] + ['oracle/evaluate', 'oracle/limits', 'oracle/modules', 'oracle/nan']
    files['engine'] = files['vm'] + ['names']
    paths = [f + '.lsrk' for f in files[group]] + SCRIPTS
    if group == 'engine':
        paths += ['oracle/wasm_inputs.rs'] + sorted(str(p.relative_to(root)) for p in (root / 'oracle/wasm_inputs').glob('*.rs'))
    return sorted(set(paths))


def record(name, group, root=Path('.')):
    h = hashlib.sha256()
    pin = os.environ['K_PIN']
    h.update(pin.encode() + b'\0')
    for path in [name + '.lsrk'] + inputs(group, root):
        h.update(path.encode() + b'\0' + (root / path).read_bytes() + b'\0')
    return dict(file=name + '.lsrk', group=group, pin=pin, sha256=h.hexdigest())


if __name__ == '__main__':
    print(json.dumps(record(sys.argv[1], sys.argv[2])))

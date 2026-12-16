"""Run only invalidated sweeps. Bind each result to the inputs seen before that run."""
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ARCHIVE = Path('oracle')
MAX = 40


def sha(data):
    return hashlib.sha256(data).hexdigest()


def digest(value):
    return sha(json.dumps(value, sort_keys=True, separators=(',', ':')).encode())


def inputs(mode):
    files = {'check.sh', 'oracle/mutate.sh', 'oracle/mutation_inputs.py', 'oracle/fast.py',
             'oracle/wasm.js', 'order', 'types.lsrk', 'storage.lsrk', 'oracle/runtime.tsv'}
    files.update(str(p) for p in Path('vendor').rglob('*') if p.is_file())
    if mode == 'owner':
        files.update(['owner.lsrk', 'scene_bridge.lsrk', 'native/packet.lsrk',
                      'oracle/owner.rs', 'oracle/budget.rs', 'oracle/pair_cases.lsrk'])
    else:
        files.update(Path('order').read_text().splitlines())
        files.update(['oracle/build.py', 'oracle/build.tsv', 'oracle/build_cases.lsrk',
                      'oracle/exports.tsv', 'oracle/wide_cases.lsrk', 'oracle/storage_cases.lsrk',
                      'oracle/private.lsrk', 'oracle/runtime.py'])
    result = {file: sha(Path(file).read_bytes()) for file in sorted(files)}
    # Only this prefix of the driver runs in the mutation copies.
    driver = Path('oracle/check.py').read_bytes()
    end = b"if mode=='owner': sys.exit()" if mode == 'owner' else b'    replay()\n    sys.exit()'
    result['oracle/check.py#'+mode] = sha(driver[:driver.index(end)+len(end)])
    return result


def mode_for(name):
    return 'owner' if name == 'owner.lsrk' else 'sample'


def receipt(name, files, report):
    pin = dict(file=name, compiler=os.environ['K_PIN'], sha256=files[name], report=sha(report))
    pin['input_sha256'] = digest(dict(**pin, inputs=files))
    return pin


def verify(pins, folder=ARCHIVE):
    index = json.loads((folder/'mutation-inputs.json').read_text())
    live = {mode: inputs(mode) for mode in {mode_for(name) for name in pins}}
    for name, pin in pins.items():
        assert pin['compiler'] == os.environ['K_PIN'], ('foreign compiler', name, pin['compiler'])
        files = live[mode_for(name)]
        assert pin == receipt(name, files, (folder/(name+'.tsv')).read_bytes()), ('stale sweep', name)
    assert live == index, 'mutation input manifest differs from checkout'
    return sorted(pins)


def cached(root, name, files):
    path = root/'mutation-pins.tsv'
    report = root/(name+'.tsv')
    if not path.exists() or not report.exists():
        return False
    with path.open() as f:
        matches = [p for p in csv.DictReader(f, delimiter='\t') if p['file'] == name]
    return matches == [receipt(name, files, report.read_bytes())]


def sweep(name, files, root):
    # Isolate attempts so a failed or interrupted process cannot certify
    # an old report. The fallback exercises the full fixed replay or both
    # native owner builds. Neither calls Cargo or regenerates Rust vectors.
    prefix = 'if [ -n "${K_SHELL_ENV:-}" ]; then . "$K_SHELL_ENV" || exit 1; fi; '
    fallback = './check.sh ' + mode_for(name)
    if name == 'storage.lsrk':
        fallback = './check.sh storage && ' + fallback
    jobs = min(2, max(1, int(os.environ.get('KMUTATE_JOBS', '2'))))
    with tempfile.TemporaryDirectory(dir=root) as d:
        out = Path(d)/(name+'.tsv')
        cmd = ['kmutate', name, '--root', '.', '--max', str(MAX), '--jobs', str(jobs),
               '--timeout', '240', '--out', str(out), '--fast', prefix+'./check.sh fast',
               '--run', prefix+fallback]
        result = subprocess.run(cmd, env=dict(os.environ, AIM_TARGET=name))
        if result.returncode not in (0, 1) or not out.is_file():
            raise RuntimeError('sweep failed for '+name)
        with out.open() as f:
            rows = list(csv.DictReader(f, delimiter='\t', quoting=csv.QUOTE_NONE))
        assert len(rows) == MAX and all(r['result'] in ('refused','SURVIVED') for r in rows), name
        assert files == inputs(mode_for(name)), ('inputs changed during sweep', name)
        out.replace(root/out.name)


def run(root, requested):
    import audit
    root.mkdir(exist_ok=True)
    names = sorted(p.name for p in Path('.').glob('*.lsrk') if p.name != 'types.lsrk')
    assert set(requested) <= set(names)
    by_mode = {mode: inputs(mode) for mode in ('sample','owner')}
    pins = []
    reusable = {n for n in names if cached(root, n, by_mode[mode_for(n)])}
    for name in names:
        files = by_mode[mode_for(name)]
        report = root/(name+'.tsv')
        if cached(ARCHIVE, name, files):
            shutil.copyfile(ARCHIVE/report.name, report)
            print('Current archive', name, flush=True)
        elif name in reusable:
            print('Current scratch result', name, flush=True)
        elif not requested or name in requested:
            print('Running', name, os.environ['K_PIN'], flush=True)
            sweep(name, files, root)
        else:
            continue
        pins.append(receipt(name, files, report.read_bytes()))
        # Preserve the completed subset for resumption after interruption.
        with (root/'mutation-pins.tmp').open('w') as f:
            w = csv.DictWriter(f, pins[0].keys(), delimiter='\t', lineterminator='\n')
            w.writeheader()
            w.writerows(pins)
        (root/'mutation-pins.tmp').replace(root/'mutation-pins.tsv')
    (root/'mutation-inputs.json').write_text(json.dumps(by_mode, sort_keys=True, indent=2)+'\n')
    if len(pins) == len(names):
        audit.verify(root)


if __name__ == '__main__':
    import audit
    root = Path(os.environ['CARGO_TARGET_DIR'])/'aim'/'mutations'
    if sys.argv[1:] == ['publish']:
        result = audit.verify(root)
        for file in ['mutation-pins.tsv','mutation-inputs.json']+[n+'.tsv' for n in result['attempted']]:
            shutil.copyfile(root/file, ARCHIVE/file)
        audit.verify()
    elif sys.argv[1:2] == ['sweep']:
        run(root, sys.argv[2:])
    else:
        sys.exit('expected sweep [file ...] or publish')

"""Replay a consumer which can import only the single published K file."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import sys
import tempfile

# kmutate launches each disposable copy outside check.sh.
if sys.argv[1:] == ['mutant']:
    os.environ.setdefault('S', tempfile.gettempdir())
import run


def stock():
    run.R = Path(os.environ['R']).resolve(strict=True)
    run.provenance()
    link = run.S / 'rust'
    if link.is_symlink():
        link.unlink()
    link.symlink_to(run.R, target_is_directory=True)
    ref = run.S / 'launch-ref'
    ref.mkdir(exist_ok=True)
    for name in ('Cargo.lock', 'launch.rs'):
        shutil.copy(run.O / name, ref)
    manifest = (run.O / 'Cargo.toml').read_text().split('[[bin]]')[0]
    (ref / 'Cargo.toml').write_text(manifest + '[[bin]]\nname="launch_vectors"\npath="launch.rs"\n')
    observed = run.run(2, 'cargo run --offline --locked --quiet --bin launch_vectors', ref)
    assert observed == (run.O / 'launch.txt').read_text(), 'launch snapshot differs from Rust'


def replay():
    code = Path('shared/launch_tests.lsrk').read_text()
    code += (run.O / 'launch_replay.lsrk').read_text()
    labels = 't e o p l z f s wt we wo wp wl wz wf ws'.split()
    rows = (run.O / 'launch.txt').read_text().splitlines()
    assert rows
    for i, row in enumerate(rows):
        items = row.split()
        assert len(items) == len(labels)
        args = ','.join(f'{name}:{item}' for name, item in zip(labels, items))
        code += f'\npub fn test_os_launch_snapshot_{i}() -> u32:\n\treturn launch_case({args})\n'
    run.evidence['launch_snapshots'] = len(rows)
    return code


def check(mode):
    source = Path('shared/launch.lsrk')
    if mode != 'mutant':
        # The shared consumer has no host ABI or private imports. Require
        # identical validators, including the seed bound, in the two builds.
        original = Path('time.lsrk').read_text()
        bound = next(line for line in original.splitlines() if line.startswith('const OS_SEED_LIMIT:'))
        validators = original[original.index('pub fn os_wall('):original.index('@export_abi\npub fn os_clock')]
        assert bound+'\n\n'+validators.replace('@export_abi\n','') in source.read_text()
    if mode == 'stock':
        stock()
    if mode == 'mutant':
        shutil.copy(source, run.S / source.name)
    else:
        run.verify('launch', source.read_text())
    name = 'launch_tests'
    code = replay()
    run.parity(name, code)
    if mode == 'mutant':
        return
    run.wasm(name)
    log = run.run(2, f'node oracle/wasm.js {run.S}/{name}.wasm')
    passed = run.evidence['native'][name]
    assert f'{name}.wasm {passed} passed' in log, log
    run.evidence['wasm'][name]['passed'] = passed
    print(log.strip())
    if mode == 'stock':
        run.evidence['shared_sha256'] = hashlib.sha256(source.read_bytes()).hexdigest()
        (run.S / 'launch-evidence.json').write_text(json.dumps(run.evidence, indent=2)+'\n')


if __name__ == '__main__':
    mode = sys.argv[1]
    if mode == 'mutant':
        with tempfile.TemporaryDirectory() as work:
            run.S = Path(work)
            check(mode)
    else:
        assert mode in ('stock', 'k')
        check(mode)

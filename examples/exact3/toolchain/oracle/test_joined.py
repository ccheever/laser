"""Check build dispatch and failure propagation independently of compiler timings."""
import os
from pathlib import Path
import subprocess
import tempfile

from source import groups


# This stub exercises the driver only. The real build must also run on a clean tree.
STUB = r'''#!/usr/bin/env python3
import os, sys
from pathlib import Path
args = sys.argv[1:]
assert args[1] == 'xtc.lsrk' and '--lean' in args
if args[0] == 'verify':
    step = 'verify'
elif args[0] == 'build' and '--static-lib' in args:
    step = 'native'
elif args[0] == 'build' and '--target=wasm32' in args:
    step = 'wasm32'
else:
    raise SystemExit(2)
with Path('calls').open('a') as f:
    print(step, file=f)
if os.environ['FAIL'] == step:
    raise SystemExit(73)
if step == 'native':
    Path(args[args.index('--static-lib')+1]).write_bytes(b'!<arch>\nx')
    Path('xtc.rs').write_text('bindings')
if step == 'wasm32' and os.environ['FAIL'] != 'missing':
    Path(args[args.index('-o')+1]).write_bytes(b'\0asm\1\0\0\0x')
print('LEAN 1/2')
'''


def check(root, tree):
    (tree/'oracle').mkdir()
    for file in ('check.sh', 'types.lsrk', 'GROUPS.tsv', 'SEAMS.tsv', 'vendor', 'shared'):
        (tree/file).symlink_to(root/file)
    for file in ('check.py', 'source.py', 'scope.py', 'joined.py', 'replay.py', 'inventory.csv'):
        (tree/'oracle'/file).symlink_to(root/'oracle'/file)
    for row in groups(root):
        (tree/row['group']).symlink_to(root/row['group'])
    stub = tree/'compiler'
    stub.write_text(STUB)
    stub.chmod(0o700)
    env = dict(os.environ, CARGO_TARGET_DIR=str(tree/'out'), LASER=str(stub), SDKROOT='/',
               LASER_LEAN_CHECK=str(stub), LASER_CACHE_DIR=str(tree/'cache'), K_PIN='stub')
    env.pop('RUST_TREE', None)
    calls = tree/'out/xtc/calls'

    def run(fail, expected):
        calls.unlink(missing_ok=True)
        result = subprocess.run(['./check.sh', 'build'], cwd=tree, env=dict(env, FAIL=fail),
                                capture_output=True, text=True)
        assert (result.returncode == 0) == (fail == ''), result.stderr
        assert (calls.read_text().split() if calls.exists() else []) == expected, result.stderr
        return result.stderr

    steps = ['verify', 'native', 'wasm32']
    run('', steps)
    source = (calls.parent/'xtc.lsrk').read_text()
    assert 'fn test_' not in source and 'pub fn xtc_complete_new(' in source
    assert 'libxtc.wasm' in run('missing', steps)
    for i, step in enumerate(steps):
        run(step, steps[:i+1])
    (tree/'publish').unlink()
    assert 'missing group publish' in run('group', [])
    print('Both targets, stale output, all three failures and absent group checked')


if __name__ == '__main__':
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(__file__).resolve().parents[1], Path(tmp))

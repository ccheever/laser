"""Check build dispatch and failure propagation independently of compiler timings."""
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

from production import assemble
from scope import published
from source import groups, plan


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


def check_group_imports(root, tree):
    # These groups first exposed missing siblings in two consecutive merges.
    for group, expected in [('storage', ('parent', 'complete', 'index')),
                            ('transport', ('download', 'transfer', 'parts'))]:
        work = tree/group
        work.mkdir(parents=True)
        source = assemble(root, work, {group})
        for suite in expected:
            name = 'xtc_'+suite+'.lsrk'
            assert source.count(f'from "{name}" import ') == 1, (group, name)
            assert (work/name).read_bytes() == (root/'shared'/suite/name).read_bytes(), name
        for path in ('lease.lsrk', 'paths/paths.lsrk'):
            assert (work/Path(path).name).read_bytes() == (root/'shared'/path).read_bytes(), path


def import_objects(download):
    download.write_text('from "xtc_objects.lsrk" import XtcObjects, xtc_objects_new\n'+download.read_text()+
                        '\npub fn xtc_dependency_probe() -> u32:\n'
                        '\tlet objects=xtc_objects_new()\n\treturn objects.count\n')


def check(root, tree):
    check_group_imports(root, tree/'isolated')
    (tree/'oracle').mkdir()
    shutil.copytree(root/'shared', tree/'shared')
    for file in ('check.sh', 'types.lsrk', 'GROUPS.tsv', 'SEAMS.tsv', 'vendor'):
        (tree/file).symlink_to(root/file)
    for file in ('check.py', 'source.py', 'scope.py', 'joined.py', 'production.py', 'replay.py', 'inventory.csv'):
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
    assert 'fn test_' not in source
    files = [p for group in plan(root).values() for p in group]
    files.extend(folder/('xtc_'+folder.name+'.lsrk') for folder in published(root))
    staged = '\n'.join(p.read_text() for p in calls.parent.glob('*.lsrk'))
    for path in files:
        for name in re.findall(r'^pub fn (xtc_\w+)\(', path.read_text(), re.M):
            assert staged.count('pub fn '+name+'(') == 1, (path, name)
    assert 'libxtc.wasm' in run('missing', steps)
    for i, step in enumerate(steps):
        run(step, steps[:i+1])
    # A warm target must not hide either missing source. Restore each
    # before the next build so these failures are independent.
    for suite in ('download', 'complete'):
        module = tree/'shared'/suite/('xtc_'+suite+'.lsrk')
        data = module.read_bytes()
        assert (calls.parent/module.name).read_bytes() == data
        module.unlink()
        assert module.name in run('absent', [])
        module.write_bytes(data)
    # Model a new caller in the scratch copy only. The assembler must
    # discover the sibling through another module and stop inlining it.
    download = tree/'shared/download/xtc_download.lsrk'
    import_objects(download)
    run('', steps)
    objects = tree/'shared/objects/xtc_objects.lsrk'
    assert (calls.parent/objects.name).read_bytes() == objects.read_bytes()
    assert 'pub fn xtc_objects_new(' not in (calls.parent/'xtc.lsrk').read_text()
    (tree/'publish').unlink()
    assert 'missing group publish' in run('group', [])
    print('Both targets, group imports, missing and transitive siblings, stale output and all failures checked')


if __name__ == '__main__':
    with tempfile.TemporaryDirectory() as tmp:
        check(Path(__file__).resolve().parents[1], Path(tmp))

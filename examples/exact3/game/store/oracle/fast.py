"""Run just one module's committed vectors before trying all native builds."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from mutation import CASES, native, portable


def vectors(path, folder):
    if path == Path('index/edits.lsrk'):
        from isolate import edit_fixture
        unit = folder/'edit.lsrk'
        unit.write_text(edit_fixture())
        return unit
    group = path.parts[0]
    if group == 'shared':
        client = path.with_name(path.stem+'_test.lsrk')
        if path.parent == Path('shared/core'):
            for p in [*path.parent.glob('*.lsrk'), Path('shared/kind.lsrk')]:
                shutil.copyfile(p, folder/p.name)
            return folder/client.name
        return client
    src = path.with_suffix('').as_posix()
    extra = Path(group)/'oracle/sources.txt'
    if extra.exists() and (src == 'base/page/lifecycle' or path.name in extra.read_text().splitlines()):
        from local import program
        source, replay, _ = program(group)
        code = source+'\n'+replay
    elif src in CASES:
        code = portable(src)
    elif src.endswith(('directory_owner', '/owner')):
        # The native Rust owner session is not a freestanding Wasm program.
        # Check its K module here. The full stage builds the native session.
        from owners import assemble
        owner = {'base/page/owner':'page', 'base/page/directory_owner':'slots',
                 'base/owner':'ties', 'holds/owner':'holds'}[src]
        raw = (Path('oracle')/owner/'vectors.csv').read_text()
        code = assemble(owner, raw, Path('oracle/base/vectors.csv').read_text())[-1]
        unit = folder/'owner.lsrk'
        unit.write_text(code)
        subprocess.run([os.environ['LASER'], 'check', unit], check=True)
        return None
    else:
        code = native(src, folder)
    unit = folder/'replay.lsrk'
    unit.write_text(code)
    return unit


def fast(path):
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as directory:
        folder = Path(directory)
        client = vectors(path, folder)
        if client is None:
            return
        module = folder/'vector.wasm'
        subprocess.run([os.environ['LASER'], 'build', client, '--target=wasm32',
                        '--release', '--lean', '-o', module], check=True)
        count = int(subprocess.check_output(['node', 'oracle/wasm.js', module]))
        assert count == client.read_text().count('pub fn test_gs_') > 0


if __name__ == '__main__':
    fast(Path(sys.argv[1]))

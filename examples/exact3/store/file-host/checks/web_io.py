"""Borrow the owner's SwIo in the file-host read trace on both targets."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import sys
import tempfile

import seams


def check():
    root = Path.cwd()
    target = Path(os.environ['CARGO_TARGET_DIR']) / 'file_host_web'
    target.mkdir(exist_ok=True)
    os.environ['CARGO_TARGET_DIR'] = str(target)
    os.environ.setdefault('RUST_TREE', str(target))
    import run
    inputs = ['types.lsrk', 'vendor/web/shared/io.lsrk', 'shared/read_trace.lsrk',
              'checks/web_io_tests.lsrk', 'oracle/portable.cjs']
    result = dict(compiler_pin=run.pin, compiler_sha256=run.evidence['compiler_sha256'],
                  sources={f: hashlib.sha256(Path(f).read_bytes()).hexdigest() for f in inputs})
    with tempfile.TemporaryDirectory(dir=target) as scratch:
        folder = Path(scratch)
        for src, dst in zip(inputs, ['types.lsrk','shared/io.lsrk','shared/read_trace.lsrk',
                                     'shared/web_io_tests.lsrk','oracle/portable.cjs']):
            (folder / dst).parent.mkdir(exist_ok=True)
            shutil.copyfile(src, folder / dst)
        stage = folder / 'stage'
        stage.mkdir()
        code = Path('checks/web_io_tests.lsrk').read_text()
        try:
            os.chdir(folder)
            result['wasm32'] = seams.wasm(stage, code)
            native = json.loads(seams.invoke(stage, run.laser, 'test', 'portable.lsrk', '--json'))
            assert Path(seams.executed(native, code)).name == 'portable.lsrk'
            assert native['passed'] == result['wasm32']['passed'] == 1
            assert set(native['arms']) == {'native-o3','native-asan-ubsan','pilot'}
            result.update(arms=native['arms'], passed=native['passed'])
        finally:
            os.chdir(root)
    Path('web-io.json').write_text(json.dumps(result,indent=2)+'\n')
    print('Read trace matched SwIo on three test arms and wasm32')


if __name__ == '__main__':
    check()

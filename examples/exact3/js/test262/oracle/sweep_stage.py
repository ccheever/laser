"""Rust-free sweep stages. Use the same K tests on Wasm first, then on all native arms."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile


def inputs(root, module):
    # Hash precisely the cases this stage compiles, even in a shared test file.
    paths = ['vendor/base/text.lsrk', 'unicode.lsrk', 'bytes.lsrk']
    if module in ('meta', 'stream', 'bytes'):
        paths += ['meta.lsrk', 'stream.lsrk', 'oracle/pages.txt']
        pattern = 'meta_|refuse_then_retry'
        if module == 'bytes':
            pattern += '|bytes_'
    else:
        raise ValueError(module)
    parts = {path: (root/path).read_bytes() for path in paths}
    for path in ['oracle/vectors.txt', 'oracle/private.txt']:
        tests = re.split(r'(?=^pub fn test_)', (root/path).read_text(), flags=re.M)
        parts[path] = ''.join(t for t in tests if re.match('pub fn test_('+pattern+')', t)).encode()
    return parts


def replay(root, module, fast):
    code = b'\n'.join(inputs(root, module).values()).expandtabs(2)
    count = code.count(b'pub fn test_')
    assert count
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as temp:
        d = Path(temp)
        (d/'focus.lsrk').write_bytes(code)
        laser = os.environ['LASER']
        if fast:
            subprocess.run([laser, 'build', 'focus.lsrk', '--target=wasm32', '--release',
                            '--lean', '-o', 'focus.wasm'], cwd=d, check=True, stdout=subprocess.DEVNULL)
            actual = subprocess.check_output(['node', root/'oracle/wasm.js', 'focus.wasm'], cwd=d, timeout=5)
            assert int(actual) == count
        else:
            p = subprocess.run([laser, 'test', 'focus.lsrk', '--json'], cwd=d, stdout=subprocess.PIPE)
            result = json.loads(p.stdout)
            if p.returncode:
                print(result['failures'][:3], [e.get('error') for e in result['entries']])
            p.check_returncode()
            assert result['ok'] and result['passed'] == count
            assert len(result['entries']) == 1 and result['entries'][0]['status'] == 'complete'
    print(module, 'wasm' if fast else 'native and Pilot', count)
    return count


if __name__ == '__main__':
    replay(Path.cwd(), sys.argv[1], sys.argv[2] == 'fast')

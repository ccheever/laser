"""Run the worker publication vectors on their minimal K dependencies."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile


def inputs(root, module):
    assert module == 'workers'
    paths = ['vendor/base/text.lsrk', 'unicode.lsrk', 'bytes.lsrk', 'workers.lsrk']
    parts = {path: (root/path).read_bytes() for path in paths}
    cli = (root/'cli.lsrk').read_bytes()
    parts['cli.lsrk'] = (cli[cli.index(b'fn t262_name('):cli.index(b'@export_abi\npub fn t262_command')]
                         + cli[cli.index(b'@export_abi\npub fn t262_worker'):cli.index(b'@export_abi\npub fn t262_option')])
    for path in ['oracle/vectors.txt', 'oracle/private.txt']:
        tests = re.split(rb'(?=^pub fn test_)', (root/path).read_bytes(), flags=re.M)
        parts[path] = b''.join(t for t in tests if t.startswith(b'pub fn test_jobs_'))
    return parts


if __name__ == '__main__':
    root = Path.cwd()
    code = b'\n'.join(inputs(root, sys.argv[1]).values()).expandtabs(2)
    count = code.count(b'pub fn test_')
    assert count >= 17
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as temp:
        (Path(temp)/'jobs.lsrk').write_bytes(code)
        laser = os.environ['LASER']
        if sys.argv[2] == 'fast':
            subprocess.run([laser, 'build', 'jobs.lsrk', '--target=wasm32', '--release',
                            '--lean', '-o', 'jobs.wasm'], cwd=temp, check=True, stdout=subprocess.DEVNULL)
            actual = subprocess.check_output(['node', root/'oracle/wasm.js', 'jobs.wasm'], cwd=temp, timeout=5)
            assert int(actual) == count
        else:
            result = json.loads(subprocess.check_output([laser, 'test', 'jobs.lsrk', '--json'], cwd=temp))
            assert result['ok'] and result['passed'] == count
            assert len(result['entries']) == 1 and result['entries'][0]['status'] == 'complete'
    print('workers', sys.argv[2], count)

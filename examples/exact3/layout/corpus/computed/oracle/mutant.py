"""Run fixed vectors on the actual kmutate copy. Only a named failed test counts."""
import hashlib
import json
import lzma
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

root = Path(os.environ['KMUTATE_ROOT']).resolve()
driver = Path(os.environ['LC_ORACLE']).resolve()
sys.path.insert(0, str(driver))
from focused import select
from run import suite, imports, join, LASER

os.chdir(driver.parent)
code = imports() + join([root/f for f in (root/'join.txt').read_text().splitlines()])
tests = suite(list(map(json.loads, lzma.decompress((root/'oracle/cases.jsonl.xz').read_bytes()).splitlines())))
path = root/os.environ['LC_SAMPLE_FILE']
if sys.argv[1:] == ['fast']:
    tests = select(path, code, tests)
with tempfile.TemporaryDirectory() as work:
    src = Path(work)/'test.lsrk'
    src.write_text(code+'\n'+tests.replace('pub fn test_lc_', '@export_abi\npub fn test_lc_'))
    obj = src.with_suffix('.wasm')
    flags = ['--dev'] if sys.argv[1:] == ['fast'] else ['--release', '--lean']
    subprocess.run([LASER, 'build', src, *flags, '--target=wasm32', '-o', obj],
                   check=True, stdout=subprocess.DEVNULL)
    result = subprocess.run(['node', root/'oracle/witness.js', obj], capture_output=True, text=True)
    if result.returncode:
        # A trap inside a named test and an explicit false are both failures.
        error = re.fullmatch(r'(laser_test_lc_\w+)\n', result.stderr)
        if not error:
            raise RuntimeError(result.stderr)
        witness = error[1][6:]
        assert 'pub fn '+witness+'(' in tests
        out = Path(os.environ['LC_WITNESSES'])/hashlib.sha256(path.read_bytes()).hexdigest()
        original = (driver.parent/'computed'/path.name).read_text().splitlines()
        changed = path.read_text().splitlines()
        assert len(original) == len(changed)
        line, = [i for i in range(len(original)) if original[i] != changed[i]]
        out.write_text(json.dumps([line+1, changed[line], witness]))
        sys.exit(1)
    assert int(result.stdout) == tests.count('pub fn test_lc_')

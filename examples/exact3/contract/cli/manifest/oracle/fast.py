"""Run only this module's recorded vectors in Wasm before the native test."""
import os
import re
import subprocess
import sys
from pathlib import Path

test = sys.argv[1] + '_test.lsrk'
names = re.findall(r'^pub fn (test_cli_\w+)\(', Path(test).read_text(), re.M)
assert names and len(set(names)) == len(names)
exports = [a for n in names for a in ('--wasm-export', 'laser_' + n)]
subprocess.run([os.environ['LASER'], 'build', test, '--release', '--lean',
                '--target=wasm32', *exports, '-o', 'sample.wasm'], check=True)
subprocess.run(['node', 'wasm.js', 'sample.wasm', *names], check=True, timeout=30)

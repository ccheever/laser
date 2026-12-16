"""Check build dispatch and failure handling independently of the real compiler."""
import json
import os
from pathlib import Path
import subprocess as sp
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]

# The normal joined check provides the expected production source digest.
DRIVER = '''#!/usr/bin/env python3
import hashlib, json, os, sys
from pathlib import Path
tool = Path(sys.argv[0]).name
cmd, *args = sys.argv[1:]
target = 'wasm32' if '--target=wasm32' in args else 'native'
with open(os.environ['TRACE'], 'a') as log:
    print(tool, cmd, target, file=log)
assert tool == 'laser' and cmd == 'build'
assert '--lean' in args and '--release' in args and '--json' in args
assert hashlib.sha256(Path(args[0]).read_bytes()).hexdigest() == os.environ['SOURCE']
artifact = Path(args[args.index('-o' if target == 'wasm32' else '--static-lib')+1])
fault = os.environ.get(target)
if fault == 'exit':
    sys.exit(7)
if fault != 'missing':
    artifact.write_bytes(b'output')
print(json.dumps(dict(ok=fault != 'reject', verification_mode='none' if fault == 'skip' else 'lean4',
                      lean_approved=1, lean_total=2)))
'''


class BuildMode(unittest.TestCase):
    def invoke(self, **fault):
        with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as work:
            folder = Path(work)
            trace = folder/'commands'
            for tool in ('laser', 'rustc', 'cargo', 'node'):
                path = folder/tool
                path.write_text(DRIVER)
                path.chmod(0o755)
            env = dict(PATH=str(folder)+os.pathsep+os.environ['PATH'], LASER=str(folder/'laser'),
                       LASER_CACHE_DIR=str(folder), LASER_LEAN_CHECK='unused', TRACE=str(trace),
                       SOURCE=json.loads((ROOT/'joined.json').read_text())['source_sha256'], **fault)
            result = sp.run([ROOT/'check.sh', 'build'], cwd=folder, env=env, capture_output=True)
            expected = ['laser build native']
            if 'native' not in fault:
                expected.append('laser build wasm32')
            self.assertEqual(trace.read_text().splitlines(), expected)
            self.assertEqual(result.returncode == 0, not fault, result.stderr)

    def test_only_two_builds(self):
        self.invoke()

    def test_each_target_must_succeed(self):
        for target in ('native', 'wasm32'):
            for failure in ('exit', 'reject', 'skip', 'missing'):
                with self.subTest(target=target, failure=failure):
                    self.invoke(**{target: failure})


if __name__ == '__main__':
    unittest.main()

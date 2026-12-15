"""Run the vendored numeric modules against exact-num's native test snapshot."""
import os
from pathlib import Path
import re
import shlex
import subprocess
import tempfile

parts = 'base records decimal writer lib date digits text utf8 js piece tests'.split()
source = '\n'.join(Path(p + '.lsrk').read_text() for p in parts)
tests = re.findall(r'(?m)^pub fn (test_\w+)\(\) -> bool:', source)
assert len(tests) == 186
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as wd:
    os.chdir(wd)
    Path('numtest.lsrk').write_text(source)
    subprocess.run([os.environ['LASER'], 'build', 'numtest.lsrk', '--lean', '--dev',
                    '--emit-abi', 'abi'], check=True)
    checks = ''.join(f'if (laser_{test}(&ok) || !ok) return 1;\n' for test in tests)
    Path('test.c').write_text('#include "abi/numtest.c"\nint main(void) { bool ok;\n'
                              + checks + 'return 0; }\n')
    subprocess.run([*shlex.split(os.environ.get('CC', 'cc')), '-std=c11', '-O0',
                    '-ffp-contract=off', 'test.c', '-lm', '-o', 'trial'], check=True)
    subprocess.run(['./trial'], check=True)

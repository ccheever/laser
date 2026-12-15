"""Run committed Rust oracle examples against the local K implementation."""
import gzip
import os
from pathlib import Path
import re
import subprocess
import tempfile

sources = """masks.lsrk generated.lsrk types.lsrk disk.lsrk paths.lsrk crash.lsrk snapshot.lsrk vendor/base/006/text.lsrk utf8.lsrk components.lsrk names.lsrk native.lsrk images.lsrk explorer.lsrk view.lsrk driver.lsrk subject.lsrk traversal.lsrk
masks_tests.lsrk driver_tests.lsrk subject_tests.lsrk""".split()
program = '\n'.join(Path(name).read_text() for name in sources)
program += gzip.decompress(Path('oracle/vectors.lsrk.gz').read_bytes()).decode()
tests = re.findall(r'^pub fn (test_\w+)\(\) -> bool:', program, re.M)
assert tests
program += '\npub fn regression(start: u32) -> u32:\n\tfacets no_gc, fuel\n'
for i, name in enumerate(tests, 1):
    program += f'\tif start<={i} and not {name}(): return {i}\n'
program += '\treturn 0\n'

with tempfile.TemporaryDirectory() as tmp:
    joined = Path(tmp) / 'regression.lsrk'
    joined.write_text(program)
    result = subprocess.check_output(
        [os.environ['LASER'], 'run', joined, '--entry', 'regression', '--', '1'], text=True)
    failed = int(result)
    if failed:
        raise SystemExit('mismatch in ' + tests[failed-1])
    print(len(tests), 'committed vectors matched')

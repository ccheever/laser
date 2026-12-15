"""Run the complete committed replay in kmutate's private working copy."""
import os
from pathlib import Path
import runpy
import re

root = Path(os.environ['KMUTATE_ROOT']).resolve()
assert root == Path.cwd()
work = root / 'probe'
work.mkdir()
os.environ['GR_WORK'] = str(work)
runpy.run_path('oracle/build.py')
# Try boundary probes and the first batch of each operation early.
# Every batch must still pass. Each test starts in a fresh Pilot state.
joined = work / 'test.lsrk'
lib, *tests = re.split(r'(?m)(?=^pub fn test_gr_)', joined.read_text())
def priority(test):
    name = test.split('(', 1)[0]
    if name.endswith('split_hash'):
        return 3
    match = re.search(r'_(\d+)$', name)
    return (1 if match[1] == '0' else 2) if match else 0
joined.write_text(lib + '\n'.join(sorted(tests, key=priority)))
pilot = os.environ['GR_PILOT']
os.execv(pilot, [pilot, str(work / 'test.lsrk')])

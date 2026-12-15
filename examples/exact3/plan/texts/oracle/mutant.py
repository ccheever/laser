"""kmutate runs this in a copy of plan/. Use the same K tests and capture."""
import os
from pathlib import Path
import re
import subprocess
import tempfile
from replay import joined, replay, src

counts, cases = replay((src/'oracle/vectors.bin').read_bytes())
tests = joined() + cases
calls = re.findall(r'^pub fn (test_plan_\w+)\(\) -> bool:', tests, re.M)
assert len(calls) == tests.count('pub fn test_plan_') and calls
tests += '\n@export_abi\npub fn plan_texts_suite() -> u32:\n\tfacets no_gc, fuel\n'
for i, name in enumerate(calls, 1):
    tests += f'\tif not {name}(): return {i}\n'
tests += '\treturn 0\n'

with tempfile.TemporaryDirectory(dir=os.environ.get('TMPDIR')) as tmp:
    work = Path(tmp)
    (work/'suite.lsrk').write_text(tests)
    subprocess.run([os.environ['LASER'], 'build', 'suite.lsrk', '--lean', '--dev',
                    '--emit-abi', 'abi'],
                   stdout=subprocess.DEVNULL, cwd=work, check=True)
    from capacity import prepare
    subprocess.run(prepare(work,work/'abi','suite',suite=True),cwd=work,check=True)
    subprocess.run(['./capacity',src/'oracle/vectors.bin'],cwd=work,check=True,timeout=20)
    print(sum(counts.values()), 'vectors in', len(calls), 'K tests')

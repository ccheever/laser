"""Check the original successful baseline, then replay the surviving edits."""
from pathlib import Path
import csv
import os
import re
import subprocess
import tempfile

import seams


def replay(change):
    module = Path(change['file'])
    test = module.with_name(module.stem + '_tests.lsrk')
    code = test.read_text()
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        work = Path(tmp)
        seams.wasm(work, code)
        staged = work / module.name
        lines = staged.read_text().splitlines(keepends=True)
        number = int(change['line']) - 1
        old = change['was']
        assert lines[number].count(old) == 1, (change, lines[number])
        lines[number] = lines[number].replace(old, change['became'])
        staged.write_text(''.join(lines))
        seams.invoke(work, os.environ['LASER'], 'build', 'portable.lsrk',
                     '--release', '--lean', '--target=wasm32')
        tests = ['oracle/portable.cjs']
        if (work / 'refusals.json').exists():
            tests.append('checks/refusals.cjs')
        for driver in tests:
            result = subprocess.run(['node', Path(driver).resolve()], cwd=work,
                                    text=True, capture_output=True, timeout=20)
            if result.returncode:
                hit = re.search(r'AssertionError .*?: ((?:test|refuse)_fh_\w+)', result.stderr)
                assert hit and hit[1] in code, result.stderr
                return hit[1]
        raise AssertionError(change)


if __name__ == '__main__':
    with open('shared/regressions.tsv') as stream:
        for change in csv.DictReader(stream, delimiter='\t'):
            print(change['file'], change['line'], replay(change), flush=True)

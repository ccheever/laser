"""Run both already-built release suites with every non-ignored test."""
from collections import Counter
import json
import os
from pathlib import Path
import re
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from adapter.suites import read


def compare(work):
    roots = {'stock': Path(os.environ['RUST_TREE']).resolve(), 'adapter': work/'integrated'}
    observed = {}
    diagnostics = {}
    for name, root in roots.items():
        listing = (work/f'{name}-lists.log').read_text()
        program, = re.findall(r'^\s+Running tests/suite.rs \((.+)\)$', listing, re.M)
        path = work/f'{name}-release-suite.log'
        with path.open('w') as log:
            rc = subprocess.call([root/'game'/program, '--test-threads=1'], cwd=root/'game/core',
                                 stdout=log, stderr=subprocess.STDOUT)
        cases = read(path)
        observed[name] = cases
        failures = [test for test, status in cases if status == 'FAILED']
        print(name, rc, path.read_text()[-600:])
        if rc:
            assert rc == 101 and failures == ['cow_paging_020::column_copy_stats_and_audit']
            diagnosis, = re.findall(r'core/tests/cow_paging_020.rs:101:5:\n([^\n]+\n  left: 0\n right: 16)', path.read_text())
            diagnostics[name] = diagnosis
        else:
            assert not failures
    a, b = observed.values()
    assert a == b, (a-b, b-a)
    assert diagnostics.get('stock') == diagnostics.get('adapter')
    return dict(command='release suite executable --test-threads=1', diagnostics=diagnostics,
                counts=dict(Counter(status for _, status in a.elements())), failures=failures)


if __name__ == '__main__':
    folder = Path(sys.argv[1]).resolve()
    receipt = folder/'evidence.json'
    evidence = json.loads(receipt.read_text())
    result = compare(folder)
    rung = evidence['rungs']['3']
    rung['suites']['release_suite'] = result
    rung['complete'] = rung['complete'] and not result['failures']
    receipt.write_text(json.dumps(evidence, indent=2)+'\n')
    print('Rung 3 complete', rung['complete'])

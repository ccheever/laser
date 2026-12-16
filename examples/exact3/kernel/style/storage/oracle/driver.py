"""Run from the style root, writing results only in storage and scratch."""
import hashlib
import json
import os
import sys
from pathlib import Path

here = Path('storage')
sys.path.insert(0, str(Path('oracle').resolve()))
import check as c


def start():
    c.work.mkdir(exist_ok=True, parents=True)
    pin = os.environ['K_PIN']
    c.report['compiler_pin'] = c.run('git', 'rev-parse', '--verify', pin+'^{commit}').strip()
    c.report['rustc'] = c.run('rustc', '--version').strip()
    assert c.report['rustc'].split()[1] == os.environ['RUSTUP_TOOLCHAIN']
    assert c.report['rust_pin']
    c.report['compiler_sha256'] = hashlib.sha256(Path(c.laser).read_bytes()).hexdigest()


# Every invocation in this harness names one K source. Reject incomplete
# test entries even if some other check in that entry caught the fault.
raw_run = c.run


def checked(*args, **kwargs):
    output = raw_run(*args, **kwargs)
    if args[:2] == (c.laser, 'test'):
        result = json.loads(output)
        assert result['test_report_version'] == 2 and not result['entry_errors']
        entry, = result['entries']
        assert entry['status'] == 'complete' and Path(entry['path']) == Path(args[2])
        tests = entry['tests']
        assert tests and all(t['status'] in ('passed', 'failed') for t in tests)
        assert len(tests) == result['passed'] + result['failed']
    return output


c.run = checked

"""Run from the style root, writing build artifacts and evidence to scratch."""
import hashlib
import json
import re
import os
import sys
from pathlib import Path

here = Path('storage')
sys.path.insert(0, str(Path('oracle').resolve()))
import check as c


def start():
    c.work.mkdir(exist_ok=True, parents=True)
    version = c.run(c.laser, '--version').strip()
    pin = re.search(r'\bgit=([0-9a-f]{40})\b', version)
    assert pin and pin[1] == os.environ['K_PIN'], (version, os.environ['K_PIN'])
    c.report['compiler_pin'] = pin[1]
    c.report['compiler_version'] = version
    c.report['rustc'] = c.run('rustc', '--version').strip()
    assert c.report['rustc'].split()[1] == os.environ['RUSTUP_TOOLCHAIN']
    assert c.report['rust_pin']
    c.report['compiler_sha256'] = hashlib.sha256(Path(c.laser).read_bytes()).hexdigest()


def cargo_bindings():
    # Keep paths with spaces intact and invalidate consumers when the
    # actual implementation changes, even with unchanged function types.
    digest=hashlib.sha256((c.abi/'liblaser_style.rlib').read_bytes()).hexdigest()[:16]
    flags='\x1f'.join([f'--cfg=ks_binding_{digest}',f'-Ldependency={c.abi}',
                        f'--extern=laser_style={c.abi}/liblaser_style.rlib'])
    return dict(CARGO_ENCODED_RUSTFLAGS=flags,CARGO_ENCODED_RUSTDOCFLAGS=flags)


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

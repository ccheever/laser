"""Supplemental block runs. Keep upstream failures visible and compare outputs."""
from pathlib import Path
import hashlib
import lzma
import os
import re

CASE = 'insertion_reuse_without_origin_and_incremental_equals_fresh'
TARGET = 'end_to_end_reuse_and_receipts'


def compare(run, s, rust, work):
    # This suite is ignored in the default Cargo run. Record the status
    # of each test on both implementations. Compare the entire panic
    # including both canonical trees. Only pid and timing are outside it.
    outcomes = {}
    diagnostics = []
    for name, directory, target in [('stock', rust, s.parent),
                                    ('adapter', work, s/'bridge-target')]:
        args = ['cargo', 'test', '--offline', '--locked', '-p', 'exact-layout-block',
                '--test', TARGET, '--', '--ignored', '--test-threads=1']
        log = run(3, *args, cwd=directory, fail=None,
                  env=dict(os.environ, CARGO_TARGET_DIR=str(target)))
        (s/(name+'-hourly.log')).write_text(log)
        assert 'test bounded_runs_and_cancelled_restart ... ok' in log
        passed, failed = map(int, re.search(
            r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed;', log).groups())
        outcomes[name] = dict(passed=passed, failed=failed)
        if not failed:
            assert f'test {CASE} ... ok' in log
            diagnostics.append('')
            continue
        assert failed == 1
        assert f'test {CASE} ... FAILED' in log
        start = log.index('panicked at layout/block/')
        end = log.index('\nnote: run', start)
        panic = log[start:end]
        assert 'assertion `left == right` failed: uncached seed 1' in panic
        diagnostics.append(panic)
        digest = hashlib.sha256(panic.encode()).hexdigest()
        outcomes[name].update(failed_test=CASE, assertion=panic.splitlines()[1], sha256=digest)
        print(name, TARGET, passed, 'passed,', failed, 'FAILED', CASE, panic.splitlines()[1])
    assert outcomes['stock'] == outcomes['adapter']
    assert diagnostics[0] == diagnostics[1]
    if diagnostics[0]:
        assert diagnostics[0] == lzma.decompress(Path('oracle/hourly-failure.xz').read_bytes()).decode()
    outcomes['same_output'] = True
    return outcomes

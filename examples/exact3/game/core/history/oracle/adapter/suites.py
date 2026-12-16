"""Always run every target. Compare any test failures to a clean stock control."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys


def results(log):
    totals = re.findall(r'^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;', log, re.M)
    failed = sorted(re.findall(r'^test (.+?) \.\.\. FAILED$', log, re.M))
    if not totals or sum(int(r[1]) for r in totals) != len(failed):
        raise ValueError('missing or incomplete Rust test report')
    return dict(passed=sum(int(r[0]) for r in totals),
                ignored=sum(int(r[2]) for r in totals), failed=failed)


def suite(out, package, stock):
    prefix = 'stock-' if stock else ''
    game = (Path(os.environ['RUST_TREE']) if stock else out / 'integrated') / 'game'
    env = dict(os.environ)
    if stock:
        env['CARGO_TARGET_DIR'] = str(out / 'stock-target')
        for var in ['HISTORY_ABI', 'RUSTFLAGS', 'RUSTDOCFLAGS']:
            env.pop(var, None)
    path = out / (prefix + package + '.log')
    with path.open('w') as stream:
        r = subprocess.run(['cargo', 'test', '--offline', '--locked', '--no-fail-fast', '-p', package],
                           stdout=stream, stderr=subprocess.STDOUT, cwd=game, env=env)
    log = path.read_text()
    if r.returncode:
        print(log[-3000:], flush=True)
    stats = results(log)
    if bool(r.returncode) != bool(stats['failed']):
        raise RuntimeError(f'{path} cargo exit {r.returncode} did not match test results')
    # Cargo can report a target failure in addition to an ordinary test
    # failure. A compile error or process crash is never a stock exception.
    if re.search(r'^error(?:\[|: (?!test failed,|\d+ targets? failed))|process didn.t exit successfully', log, re.M):
        raise RuntimeError(f'{path} has a non-test failure')
    return stats


if __name__ == '__main__':
    out = Path(sys.argv[1])
    summary = {}
    for package in ('exact-game-core', 'exact-game-drift'):
        result = suite(out, package, False)
        if result['failed']:
            control = suite(out, package, True)
            if result != control:
                raise RuntimeError(f'{package} adapted {result}, stock {control}')
            result['stock_failures'] = control['failed']
        print(package, result, flush=True)
        summary[package] = result
    (out / 'suites.json').write_text(json.dumps(summary))

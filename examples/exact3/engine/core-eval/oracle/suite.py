"""Run a cargo test suite to the end and record its failures by test name.

WORKAROUNDS, lesson 7 of 2026-12-15: a gate that fails on any nonzero
suite code cannot pass where the stock crate's own suite fails. The check
runs every suite with --no-fail-fast and compares failure sets by name
with the stock control instead.

    python3 oracle/suite.py run NAME DIR -- cargo test ... --no-fail-fast
        writes $S/NAME.log, $S/NAME.ran and $S/NAME.failed; exits 2 when
        nothing ran (a build failure is not a test result)
    python3 oracle/suite.py same STOCK NAME [NAME ...]
        every failure of NAME is a stock failure of the same name, and
        every stock failure that NAME runs fails in NAME too
"""
import os
from pathlib import Path
import re
import subprocess
import sys

S = Path(os.environ['S'])
LINE = re.compile(r'^test (\S+) \.\.\. (ok|FAILED|ignored)', re.M)


def parse(text):
    ran, failed = set(), set()
    for name, result in LINE.findall(text):
        ran.add(name)
        if result == 'FAILED':
            failed.add(name)
    return ran, failed


def run(name, directory, command):
    r = subprocess.run(command, cwd=directory, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    (S / f'{name}.log').write_text(r.stdout)
    ran, failed = parse(r.stdout)
    results = re.findall(r'^test result: ', r.stdout, re.M)
    if not results or 'error: could not compile' in r.stdout:
        print(r.stdout[-3000:])
        print(f'{name}: no test result (exit {r.returncode})')
        sys.exit(2)
    if r.returncode != 0 and not failed:
        print(r.stdout[-3000:])
        print(f'{name}: exit {r.returncode} without a failed test')
        sys.exit(2)
    (S / f'{name}.ran').write_text(''.join(f'{t}\n' for t in sorted(ran)))
    (S / f'{name}.failed').write_text(''.join(f'{t}\n' for t in sorted(failed)))
    print(f'{name}: {len(ran)} tests, {len(failed)} failed in {len(results)} binaries')


def load(name, kind):
    return set((S / f'{name}.{kind}').read_text().split())


def same(stock, names):
    stock_ran, stock_failed = load(stock, 'ran'), load(stock, 'failed')
    bad = 0
    for name in names:
        ran, failed = load(name, 'ran'), load(name, 'failed')
        extra = failed - stock_failed
        missing = (stock_failed & ran) - failed
        for t in sorted(extra):
            print(f'{name}: {t} fails here and passes in {stock}')
        for t in sorted(missing):
            print(f'{name}: {t} fails in {stock} and passes here')
        bad += len(extra) + len(missing)
        print(f'{name}: {len(failed)} failed, {len(failed & stock_failed)} of them stock failures; '
              f'{len(ran & stock_ran)} of {len(ran)} tests are stock tests')
    print(f'{stock}: {len(stock_failed)} stock failures')
    sys.exit(1 if bad else 0)


if __name__ == '__main__':
    a = sys.argv[1:]
    if a[0] == 'run':
        assert a[3] == '--'
        run(a[1], a[2], a[4:])
    else:
        same(a[1], a[2:])

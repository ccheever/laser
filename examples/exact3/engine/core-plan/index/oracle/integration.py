"""Run the same unfiltered tests in the stock and index-only trees."""
from collections import Counter
import hashlib
import os
from pathlib import Path
import re
import subprocess

from adapter.overlay import install, MODULE
from adapter.ownership import approve
from check import WORK, RUST, TARGET, evidence


def suite(mode, cwd, package):
    census = WORK / (mode + '.tsv')
    env = dict(os.environ, CP_INDEX_CHECKS='on', CARGO_PROFILE_TEST_OVERFLOW_CHECKS='true',
               INDEX_ABI=str(WORK/'loans'), EXACT_CORE_PLAN_CENSUS_OUTPUT=str(census))
    if mode == 'index':
        env['CARGO_TARGET_DIR'] = str(TARGET/'index-adapted')
    # column_edits samples process-wide work. Keep the other tests
    # in that binary out of its measured interval on both sides.
    threads = 1 if package == 'exact-core-cost' else 2
    command = ['cargo', 'test', '--offline', '--locked', '--no-fail-fast', '-p', package,
               '--', f'--test-threads={threads}']
    if package == 'exact-core-cost':
        command.append('--show-output')
    log = WORK / f'{mode}-{package}.log'
    print('Running', log, flush=True)
    with log.open('w') as f:
        result = subprocess.run(command, cwd=cwd, env=env, stdout=f, stderr=subprocess.STDOUT)
    text = log.read_text()
    rows = re.findall(r'^test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;', text, re.M)
    passed, failed, ignored = (sum(int(row[i]) for row in rows) for i in range(3))
    tests = Counter(re.findall(r'^test (.*?) \.\.\. (ok|FAILED|ignored)', text, re.M))
    record = dict(command=' '.join(command), mode=mode, exit=result.returncode, passed=passed,
                  failed=failed, ignored=ignored, failures=[n for n,status in tests if status=='FAILED'])
    if result.returncode:
        record['errors'] = [s for s in text.splitlines() if s.startswith(('error', 'census differs'))
                            or 'panicked at' in s or 'tail receipt after' in s][:10]
    if package == 'exact-core-plan' and census.exists():
        record['census_sha256'] = hashlib.sha256(census.read_bytes()).hexdigest()
        record['census_counts'] = census.read_text().splitlines()[:3]
    memory = re.search(r'HELD first revision: one row (\d+) bytes, 10,000 rows (\d+)', text)
    if memory:
        record['held_bytes'] = list(map(int, memory.groups()))
    evidence['rungs']['3'].append(record)
    print(record, flush=True)
    return tests, record


def compare():
    dest = WORK/'overlay'
    install(RUST, dest)
    installed = (dest/MODULE).read_text()
    tests = (RUST/MODULE).read_text().split('#[test]',1)[1]
    tail = '\n#[test]' + tests
    assert installed.endswith(tail)
    approve(installed[:-len(tail)])
    issues = []
    for package in ('exact-core-plan', 'exact-core-cost'):
        reference, stock = suite('stock', RUST, package)
        adapted, actual = suite('index', dest, package)
        actual['same_outcomes'] = reference == adapted
        if package == 'exact-core-plan':
            actual['same_census'] = bool(stock.get('census_sha256') and
                                         stock['census_sha256'] == actual.get('census_sha256'))
        if (not reference or not actual['same_outcomes'] or not actual.get('same_census', True)
                or not stock['passed'] or not actual['passed'] or actual['exit'] != stock['exit']
                or stock['exit'] and (stock['failures'] != ['app_and_declared_fixture_plans']
                                       or not any('census differs' in e for e in stock['errors']))):
            issues.append(package)
    if issues:
        raise RuntimeError(f'integration diverged or incomplete: {issues}')
    evidence['integration_passed'] = all(r['exit']==0 for r in evidence['rungs']['3'])
    if not evidence['integration_passed']:
        evidence['blocker'] = 'Stock and adapted census fail. Rung 3 not awarded.'


def build():
    import shutil
    from check import LASER, run
    from published import owner
    shutil.copyfile('types.lsrk', WORK/'types.lsrk')
    (WORK/'idx.lsrk').write_text(owner())
    run(1, LASER, 'build', 'idx.lsrk', '--release', '--lean', '--owner', 'CpSizeIndex',
        '--emit-abi', 'loans', '--static-lib', 'loans/libcpindex.a')

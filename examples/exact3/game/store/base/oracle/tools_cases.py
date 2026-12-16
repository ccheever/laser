"""Replay every tools.rs case in isolation with K tracing and call omissions."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys


def replay(exe, store):
    def run(*args, mode='trace', fail=False):
        p = subprocess.run([exe, *args], env={**os.environ, 'STORE_TEST_PROBE': mode},
                           cwd=store, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        assert p.returncode == (101 if fail else 0), (args, mode, p.returncode, p.stdout[-500:])
        return p.stdout

    names = re.findall(r'^(\w+): test$', run('--list'), re.M)
    with Path('base/oracle/tools.tsv').open() as stream:
        cases = list(csv.DictReader(stream, delimiter='\t'))
    assert names and sorted(names) == sorted(c['case'] for c in cases)
    results = {}
    for case in cases:
        name = case['case']
        args = ['--test-threads=1', '--exact', name, '--nocapture']
        output = run(*args)
        assert 'test result: ok. 1 passed' in output, name
        hits = set(re.findall(r'K_REACHED (\S+) ', output))
        probes = case['entries'].split(',')
        assert set(probes) <= hits, (name, set(probes) - hits)
        for entry in probes:
            fault = run(*args, mode=entry, fail=True)
            assert 'K_SKIPPED '+entry in fault and 'test result: FAILED' in fault, (name, entry)
        results[name] = dict(reached=sorted(hits), rejected=probes)
    return results


def check(report):
    fresh = json.loads(report.read_text())
    assert fresh['rung3']['tests']['store']['failed'] == 0
    lane = Path(os.environ['LANE_ROOT'])
    store = lane/'scratch/store-overlay/game/store'
    stock = (lane/'rust/game/store/tests/tools.rs').read_bytes()
    assert (store/'tests/tools.rs').read_bytes() == stock
    log = (report.parent/'integrated.log').read_text()
    path, = {p for p in re.findall(r'Running tests/tools\.rs \((.*?)\)$', log, re.M)
             if 'exact-game-core' not in p}
    # Keep the oracle target separate from the patched package of the same name.
    command = ['cargo', 'test', '--offline', '--locked', '-p', 'exact-game-store',
               '--test', 'tools', '--', '--test-threads=1', '--format', 'pretty']
    original = subprocess.run(command, cwd=lane/'rust/game', check=True, text=True,
                              env={**os.environ, 'CARGO_TARGET_DIR': str(lane/'scratch/target')},
                              stdout=subprocess.PIPE).stdout
    results = replay(Path(path), store)
    passed = re.findall(r'^test (\w+) \.\.\. ok$', original, re.M)
    assert sorted(passed) == sorted(results), (original, sorted(results))
    evidence = dict(compiler_pin=fresh['compiler_pin'], rust_pin=fresh['rust_pin'],
                    source_sha256=fresh['source_sha256'], test_sha256=hashlib.sha256(stock).hexdigest(),
                    command='./check.sh', stock_command=command, stock_passed=len(passed),
                    cases=results, passed=len(results),
                    omissions=sum(len(r['rejected']) for r in results.values()))
    Path('base/tools-evidence.json').write_text(json.dumps(evidence, indent=2)+'\n')
    print('tools.rs', evidence['passed'], 'cases,', evidence['omissions'], 'omissions detected')


if __name__ == '__main__':
    check(Path(sys.argv[1]))

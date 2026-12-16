"""One stock execution and a checked K trace for each unmodified store test."""
from collections import defaultdict
import csv
import hashlib
import os
from pathlib import Path
import re
import subprocess


def binaries(output):
    paths = {}
    pattern = r'(?:Running|Executable) (?:unittests )?(src/lib|tests/\w+(?:/main)?)\.rs \((.*)\)$'
    for name, path in re.findall(pattern, output, re.M):
        if 'exact-game-core' not in path:
            paths[name.split('/')[1]] = Path(path)
    return paths


def replay(folder, report):
    plan = folder/'oracle/cases.tsv'
    lane = Path(os.environ['LANE_ROOT'])
    stock = lane/'rust/game/store'
    store = lane/'scratch/store-overlay/game/store'
    env = {k:v for k,v in os.environ.items()
           if k not in ('STORE_TEST_PROBE', 'SHAPES_REPLAY', 'SHAPES_PROGRAMS')}
    env['CARGO_TARGET_DIR'] = str(lane/'scratch/target')
    with plan.open() as stream:
        groups = defaultdict(dict)
        for row in csv.DictReader(stream, delimiter='\t'):
            key = (row['binary'], row['module'])
            assert row['case'] not in groups[key]
            groups[key][row['case']] = row['calls'].split(',')
    assert groups
    command = ['cargo','test','--locked','--offline','-p','exact-game-store','--no-run']
    for binary in sorted({k[0] for k in groups}):
        command += ['--lib'] if binary == 'lib' else ['--test',binary]
    built = subprocess.run(command, cwd=stock, env=env, text=True, stdout=subprocess.PIPE,
                           stderr=subprocess.STDOUT)
    assert built.returncode == 0, built.stdout
    original = binaries(built.stdout)
    adapted = binaries((report.parent/'integrated.log').read_text())
    checks = {}
    sources = {}
    with (folder/'coverage.csv').open() as stream:
        for row in csv.DictReader(stream):
            if row['kind'] != 'test':
                continue
            src = Path(row['rust_path']).relative_to('game/store')
            data = (stock/src).read_bytes()
            assert data == (store/src).read_bytes(), src
            sources[str(src)] = hashlib.sha256(data).hexdigest()
    for (binary, module), cases in groups.items():
        def run(path, args, mode=None):
            settings = env if mode is None else dict(env, STORE_TEST_PROBE=mode)
            p = subprocess.run([path, *args], cwd=stock if mode is None else store,
                               text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                               env=settings)
            fault = mode not in (None, 'trace')
            assert p.returncode == (101 if fault else 0), (binary, args, mode, p.returncode, p.stdout[-650:])
            return p.stdout

        a, b = original[binary], adapted[binary]
        assert a.resolve() != b.resolve()
        for path in (a, b):
            listed = re.findall(r'^([\w:]+): test$', run(path,['--list']), re.M)
            relevant = [n for n in listed if n.startswith(module)]
            assert sorted(relevant) == sorted(cases), (binary, module, set(relevant)^cases.keys())
        for name, calls in cases.items():
            args = ['--include-ignored','--exact',name,'--test-threads=1','--nocapture']
            control = run(a,args)
            trace = run(b,args,'trace')
            assert all('test result: ok. 1 passed' in s for s in (control,trace)), name
            hits = set(re.findall(r'K_REACHED (\S+) ', trace))
            if calls == ['-']:
                # A stock case can be a negative control for the Rust oracle
                # itself. Keep it explicit and out of the K case count.
                assert not hits, (name, hits)
                continue
            assert calls and len(set(calls)) == len(calls) and set(calls) <= hits, (name, calls, hits)
            if module == 'prepared::arrival_tests::' and 'sorted_arrival' in name:
                # The hourly arrival laws report comparison counts, including
                # the deliberately slower per-key control.
                counts = r'\d+ new and \d+ retained: \d+ comparisons; one repeated key \d+; per-key \d+'
                assert re.findall(counts, control) and re.findall(counts, control) == re.findall(counts, trace)
            for call in calls:
                negative = run(b,args,call)
                assert 'K_SKIPPED '+call in negative and 'test result: FAILED' in negative, (name,call)
            checks[binary+'/'+name] = dict(rejected=calls, reached=len(hits))
    return dict(command=command, sources=sources, plan_sha256=hashlib.sha256(plan.read_bytes()).hexdigest(),
                cases=checks, passed=len(checks), omissions=sum(len(r['rejected']) for r in checks.values()))

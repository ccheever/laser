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


def joined_call(call):
    # Follow the new runtime entry of each original group operation.
    # gs_next and gs_guard_action remain K helpers in the owner and guard.
    prefix, sep, name = call.rpartition(':')
    names = {'store.gs_bind': 'schema.gs_schema_bind',
             'store.gs_guard_action': 'store.gs_guard_new',
             'holds.gs_next': 'holds.gs_probe',
             'store.gs_through_text': 'store.gs_notice'}
    return prefix + sep + names.get(name, name)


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
            groups[key][row['case']] = [joined_call(c) for c in row['calls'].split(',')]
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
    controls = []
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
        def run(path, args, mode=None, catch=False):
            settings = env if mode is None else dict(env, STORE_TEST_PROBE=mode)
            p = subprocess.run([path, *args], cwd=stock if mode is None else store,
                               text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                               env=settings)
            fault = mode not in (None, 'trace')
            statuses = (0, 101) if fault and (binary == 'shapes' or catch) else ((101,) if fault else (0,))
            assert p.returncode in statuses, (binary, args, mode, p.returncode, p.stdout[-650:])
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
                controls.append(binary+'/'+name)
                continue
            catch = calls[0].startswith('panic:')
            if catch:
                # The original law expects a panic. A different panic in
                # setup can satisfy catch_unwind and still pass libtest.
                calls = [c.removeprefix('panic:') for c in calls]
                def panics(text):
                    return re.findall(r'panicked at ([^\n]+):\n([^\n]+)', text)
                expected = panics(control)
                assert expected and expected == panics(trace), (name,expected,panics(trace))
            assert calls and len(set(calls)) == len(calls) and set(calls) <= hits, (name, calls, hits)
            comparisons = []
            if module == 'prepared::arrival_tests::' and 'sorted_arrival' in name:
                # The hourly arrival laws report comparison counts, including
                # the deliberately slower per-key control.
                counts = r'\d+ new and \d+ retained: \d+ comparisons; one repeated key \d+; per-key \d+'
                comparisons = re.findall(counts, control)
                assert comparisons and comparisons == re.findall(counts, trace)
            observed = {}
            if binary == 'shapes' and name != 'seeded_the_judge_refuses_each_way_a_refusal_can_fail':
                # A swallowed panic may turn a coded refusal into a plain
                # refusal even though the shape judge still reports success.
                def tally(text):
                    return {key:int(n) for n,key in re.findall(
                        r'(\d+)  (ran|refused, not through the fallback|holds: [^\n]+)$', text, re.M)}
                observed = tally(control)
                assert observed and observed == tally(trace), (name, observed, tally(trace))
            changed = {}
            caught = []
            for call in calls:
                negative = run(b,args,call,catch=catch)
                assert 'K_SKIPPED '+call in negative, (name,call)
                if catch:
                    assert panics(negative) and panics(negative) != expected, (name,call)
                    caught.append(call)
                elif 'test result: FAILED' not in negative:
                    assert observed and 'test result: ok. 1 passed' in negative, (name,call)
                    altered = tally(negative)
                    assert altered and altered != observed, (name,call,altered)
                    changed[call] = altered
            checks[binary+'/'+name] = dict(rejected=calls, reached=len(hits))
            if caught:
                checks[binary+'/'+name]['panic_sites_and_messages'] = expected
                checks[binary+'/'+name]['changed_panics'] = caught
            if changed:
                checks[binary+'/'+name]['changed_verdicts'] = changed
            if comparisons:
                checks[binary+'/'+name]['comparison_counts'] = comparisons
            if observed:
                checks[binary+'/'+name]['verdicts'] = observed
    return dict(command=command, sources=sources, host_only=controls, plan_sha256=hashlib.sha256(plan.read_bytes()).hexdigest(),
                cases=checks, passed=len(checks), omissions=sum(len(r['rejected']) for r in checks.values()))

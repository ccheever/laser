"""Run the slow, explicitly ignored Rust workloads after the default gate.

Keep failures visible even if the stock binary gives the same answer.
The comparison workload is a harness-free Cargo test with its own protocol.
"""
from pathlib import Path
import json
import os
import re
import subprocess
import sys

s = Path(os.environ['S'])
cargo = 'cargo test --offline --locked --release'
collection = cargo + ' --no-fail-fast -p exact-collection'
host = cargo + ' -p exact-store-file-host --features profile-reads'
ignored = ' -- --ignored --test-threads=1'
commands = {
    'more-core': collection + ' --test acceptance --test container_cost' + ignored,
    'more-reading': collection + ' --test reading' + ignored,
    'more': cargo + ' --no-fail-fast -p exact-store-file-host --features profile-reads'
            ' --test native_collection --test collection -- mark_maintenance::'
            ' sync_parts:: sync_reading:: --ignored --test-threads=1',
    'compare': host + ' --test comparison -- compare 1 collections',
    'reference': cargo + ' -p exact-collection --test acceptance -- --ignored'
                 ' generated_window_hourly generated_window_moved_anchor_regression --test-threads=1',
}


def run():
    (s/'adapter/target').mkdir(exist_ok=True)
    for name, cmd in commands.items():
        print(cmd, flush=True)
        root = s/('stock' if name == 'reference' else 'adapter')
        with (s/(name+'.log')).open('w') as log:
            proc = subprocess.run(cmd.split(), cwd=root, stdout=log, stderr=subprocess.STDOUT)
        print(name, 'exit', proc.returncode, flush=True)


def anchors(out):
    return re.findall(r'assertion .*? failed: settled window anchor\n  left: (.*)\n right: (.*)', out)


# The first lane run split three long series from the main binary.
# A clean rerun needs only the single Cargo command above.
parts = {
    'release-series':'sync_reading::first_sync_readings',
    'hour-series':'sync_parts::parts_first_sync_readings sync_reading::first_sync_hourly',
    'extra-parts':'sync_parts::seeded_ sync_reading::counted_ sync_reading::native_',
}


def report(split=False):
    base = json.loads((s/'evidence.json').read_text())
    data = {k: base[k] for k in ['compiler_pin', 'rust_pin', 'rustc', 'host']}
    data['base_snapshot'] = '005' if split else next(Path('vendor/base').iterdir()).name
    data['suites'] = suites = {}
    jobs = commands.copy()
    if split:
        jobs.update({k:'$COLLECTION_TEST --ignored --test-threads=1 '+v for k,v in parts.items()})
    for name, cmd in jobs.items():
        log = (s/(name+'.log')).read_text()
        record = dict(command=cmd, workspace='stock' if name == 'reference' else 'adapter')
        suites[name] = record
        passed = re.findall(r'^test (\S+) (?:- should panic )?\.\.\. ok$', log, re.M)
        failed = re.findall(r'^test (\S+) (?:- should panic )?\.\.\. FAILED$', log, re.M)
        record.update(passed=passed, failed=failed)
        if name == 'compare':
            assert passed == ['compare']
            phases = {backend: re.findall(r'^ROW,'+backend+r',collections,0,([^,]+),', log, re.M)
                      for backend in ['files','native','sqlite']}
            for seq in phases.values():
                assert set(['page-1000','window-open','window-200','hole','reclaim']) <= set(seq)
            record['phases'] = phases
        else:
            pairs = re.findall(r'^test result: \S+ (\d+) passed; (\d+) failed;', log, re.M)
            individual = []
            if split and name=='more':
                record['split'] = ('Stopped the first binary with SIGTERM after ten successes as it entered '
                                   'parts_first_sync_readings, already running separately. Native marks '
                                   'completed under Cargo. The other three invocations use the same '
                                   'unmodified release collection test binary ($COLLECTION_TEST).')
                assert len(pairs)==1 and 'signal: 15' in log
                assert 'test sync_parts::parts_first_sync_readings ... error:' in log
                individual = [t for t in passed if t.startswith('sync_parts::')]
                assert individual[-1]=='sync_parts::parts_first_sync_reading_once'
                assert all(not t.startswith('sync_parts::') for t in failed)
            else:
                assert pairs and len(pairs)==len(re.findall(r'^running \d+ tests?$',log,re.M)), name
            assert sum(int(p) for p,_ in pairs) + len(individual) == len(passed), name
            assert sum(int(f) for _,f in pairs) == len(failed), name
        if failed:
            record.update(assertions=anchors(log), schedules=re.findall(r'window schedule seed .*', log))
            record['panics'] = re.findall(r"thread '.*?' .*panicked at (.*)",log)
        print(name, len(passed), 'passed,', len(failed), 'failed', flush=True)
    a,b = suites['more-core'], suites['reference']
    data['matching_anchor_failures'] = bool(b['failed']) and all(
        a.get(k) == b.get(k) for k in ['failed','assertions','schedules','panics'])
    listed = {t for m in base['rungs']['3']['declared_tests'].values() for t in m['ignored']}
    observed = [test.split('::')[-1] for name,group in suites.items()
                if name not in ('reference','compare') for k in ('passed','failed') for test in group[k]]
    assert sorted(observed)==sorted(listed), (listed-set(observed),set(observed)-listed)
    data['declared_ignored_run'] = len(observed)
    if split:
        # The source merge arrived while the long file-host series was running.
        # Compare the completed reruns, retaining the original series' provenance.
        repeat = {}
        for name, filename in [('more-core','core006'),('more-reading','reading006'),('compare','compare006')]:
            text = (s/(filename+'.log')).read_text()
            record = suites[name]
            assert re.findall(r'^test (\S+) (?:- should panic )?\.\.\. ok$',text,re.M)==record['passed']
            assert re.findall(r'^test (\S+) (?:- should panic )?\.\.\. FAILED$',text,re.M)==record['failed']
            if name=='more-core':
                assert anchors(text)==record['assertions']
                assert re.findall(r'window schedule seed .*',text)==record['schedules']
            if name=='compare':
                for backend,seq in record['phases'].items():
                    assert re.findall(r'^ROW,'+backend+r',collections,0,([^,]+),',text,re.M)==seq
            repeat[name] = record['command']
        assert 'test mark_maintenance::hole_mark_after_page ... ok' in (s/'marks006.log').read_text()
        repeat['native-marks'] = host + ' --test native_collection -- mark_maintenance:: --ignored --test-threads=1'
        data['matching_reruns_base_006'] = repeat
    (s/'extended.json').write_text(json.dumps(data, indent=2)+'\n')
    return any(test['failed'] for test in suites.values())


if __name__ == '__main__':
    run()
    failed = report()
    from schedules import replay
    replay()
    sys.exit(failed)

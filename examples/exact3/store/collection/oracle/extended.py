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


def report():
    base = json.loads(Path('evidence.json').read_text())
    data = {k: base[k] for k in ['compiler_pin', 'rust_pin', 'rustc', 'host']}
    data['suites'] = suites = {}
    for name, cmd in commands.items():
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
            assert len(pairs) == (2 if name in ['more-core','more'] else 1), name
            assert sum(int(p) for p,_ in pairs) == len(passed), name
            assert sum(int(f) for _,f in pairs) == len(failed), name
        if failed:
            record.update(assertions=anchors(log), schedules=re.findall(r'window schedule seed .*', log))
            record['panics'] = re.findall(r"thread '.*?' .*panicked at (.*)",log)
        print(name, len(passed), 'passed,', len(failed), 'failed', flush=True)
    a,b = suites['more-core'], suites['reference']
    data['matching_anchor_failures'] = bool(b['failed']) and all(
        a.get(k) == b.get(k) for k in ['failed','assertions','schedules','panics'])
    Path('oracle/extended.json').write_text(json.dumps(data, indent=2)+'\n')
    return any(test['failed'] for test in suites.values())


if __name__ == '__main__':
    run()
    sys.exit(report())

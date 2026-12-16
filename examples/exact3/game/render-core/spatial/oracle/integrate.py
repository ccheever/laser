"""Use the lead's production join and adapters, publishing only spatial evidence."""
import csv
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

group = Path(__file__).resolve().parents[1]
root = group.parent
sys.path[:0] = [str(root/'oracle'), str(root/'oracle/adapter')]
import join
from overlay import prepare

target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
target.mkdir(exist_ok=True, parents=True)
work = join.work = Path(tempfile.mkdtemp(dir=target, prefix='spatial_join.'))
rust = Path(os.environ['RUST_TREE']).resolve()
os.environ['TMPDIR'] = str(work)
os.environ['CARGO_PROFILE_DEV_DEBUG'] = '0'
print('Integration logs in', work, flush=True)


def run(*cmd, cwd=work, label=None, mode=None, fail=False):
    proc = subprocess.run(cmd, cwd=cwd, text=True, stdout=subprocess.PIPE,
                          stderr=subprocess.STDOUT,
                          env=dict(os.environ, RC_CHECK_CALL=mode or ''))
    if label:
        (work/label).write_text(proc.stdout)
    if bool(proc.returncode) != fail:
        raise SystemExit(' '.join(map(str, cmd)) + '\n' + proc.stdout[-3000:])
    return proc.stdout


def witnesses(log, game, names):
    calls = {}
    for path in re.findall(r'Running (?:unittests src/lib.rs|tests/suite.rs) \((.*)\)', log):
        if not Path(path).name.startswith(('exact_game_render_core-', 'suite-')):
            continue
        trace = run(path, 'spatial', '--show-output', '--test-threads=1',
                    cwd=game/'render-core', mode='trace', label=Path(path).name+'.log')
        passed = set(re.findall(r'^test ([\w:]+) \.\.\. ok$', trace, re.M))
        for case, body in re.findall(r'^---- ([\w:]+) stdout ----\n(.*?)(?=^---- |^successes:|\Z)', trace, re.M|re.S):
            if case not in passed:
                continue
            if case.startswith(('spatial_bound::', 'spatial_transition::')):
                assert 'ADAPTER:' in body and 'NOT RUN:' not in body, case
            for name in set(re.findall(r'ENTERED (rc_\w+)', body)) & names:
                calls.setdefault(name, []).append(('ADAPTER:' in body, path, case))
    result = {}
    for name in sorted(calls):
        for _, path, case in sorted(calls[name]):
            fault = run(path, '--exact', case, '--show-output', '--test-threads=1',
                        cwd=game/'render-core', mode=name, fail=True, label=name+'.log')
            assert 'BYPASSED '+name in fault and 'test result: FAILED' in fault, name
            result[name] = case
            break
    return result


def main():
    with (root/'GROUPS.tsv').open() as f:
        groups = list(csv.DictReader(f, delimiter='\t'))
    with (group/'coverage.csv').open() as f:
        ledger = list(csv.DictReader(f))
    assigned = next(r for r in groups if r['group']=='spatial')['paths'].split(',')
    assert sorted(r['rust_path'] for r in ledger) == sorted(assigned)
    with (root/'inventory.csv').open() as f:
        counts = {r['rust_path']:r['rust_lines'] for r in csv.DictReader(f)}
    assert all(counts[r['rust_path']]==r['rust_lines'] for r in ledger)
    from retirement import exercise
    stock = exercise(rust/'game', work, 'stock')
    build = join.join([r['group'] for r in groups])
    overlay, digest = prepare(run, work, rust, target, os.environ['LASER'], trace=True)
    game = overlay/'game'
    os.environ['CARGO_TARGET_DIR'] = str(work/'adapter-target')
    cmd = 'cargo test --offline --locked --no-fail-fast -p exact-game-render-core -p exact-game-2d -- --test-threads=2'
    log = run(*cmd.split(), cwd=game, label='adapter.log')
    packages = {}
    programs = 0
    for line in log.splitlines():
        if 'Running unittests' in line or 'Doc-tests ' in line:
            pkg = next(n for n in ('exact_game_render_core','exact_game_2d') if n in line)
        m = re.match(r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored', line)
        if m:
            programs += 1
            row = packages.setdefault(pkg, dict(passed=0, ignored=0))
            row['passed'] += int(m[1])
            row['ignored'] += int(m[2])
    assert len(packages)==2 and all(v['passed'] for v in packages.values())
    cases = {}
    for name in ('spatial::geometry::tests','spatial::edit_tests','records::spatial_store::work_tests',
                 'spatial_bound','spatial_transition'):
        cases[name] = re.findall(r'^test '+name+r'::(\w+) \.\.\. ok$',log,re.M)
        assert cases[name], name
    print(packages, cases, flush=True)
    exports = set()
    for name in (group/'sources.order').read_text().splitlines():
        exports.update(re.findall(r'@export_abi\npub fn (rc_\w+)', (group/name).read_text()))
    refused = witnesses(log, game, exports)
    missing = exports - refused.keys()
    assert exports
    # Signed zero ties and the arrival table are outside ordinary fixtures.
    exe = work/'direct'
    os.environ['OUT_DIR'] = str(work)
    run('rustc', '--edition=2021', '-O', group/'oracle/adapter/probe.rs',
        '-Lnative='+str(work), '-lstatic=joined', '-o', exe, cwd=game)
    trace = run(exe, mode='trace')
    for name in missing:
        assert 'ENTERED '+name+'\n' in trace, name
        assert 'BYPASSED '+name in run(exe, mode=name, fail=True), name
        refused[name] = 'oracle/adapter/probe.rs'
    adapted = exercise(game, work, 'adapted')
    assert adapted==stock,(adapted,stock)
    report = dict(retirement=stock.splitlines(),command=cmd, archive_sha256=digest, programs=programs,
                  packages=packages, cases=cases, refused_bypasses=refused,
                  joined={key:build[key] for key in ('sha256','native64','wasm32')})
    (work/'report.json').write_text(json.dumps(report, indent=2)+'\n')
    print('Refused', len(refused), 'early returns', flush=True)
    path = group/'evidence.json'
    evidence = json.loads(path.read_text())
    import hashlib
    from group import source
    assert evidence['source_sha256']==hashlib.sha256(source(group).encode()).hexdigest()
    evidence['rungs']['3'] = report
    path.write_text(json.dumps(evidence, indent=2)+'\n')


if __name__ == '__main__':
    main()

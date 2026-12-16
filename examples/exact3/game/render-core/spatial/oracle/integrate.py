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


def main():
    import hashlib
    from linked import source
    source_hash=hashlib.sha256(source(group).encode()).hexdigest()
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
    import bypass
    import controls
    bypass.replacements.update(controls.faults)
    cmd = 'cargo test --offline --locked --no-fail-fast -p exact-game-render-core -p exact-game-2d -- --test-threads=2'
    stock_log=run(*cmd.split(),cwd=rust/'game',label='stock-suite.log')
    build = join.join([r['group'] for r in groups])
    overlay, digest = prepare(run, work, rust, target, os.environ['LASER'], trace=True)
    game = overlay/'game'
    os.environ['CARGO_TARGET_DIR'] = str(target/'spatial-integration')
    active=controls.entries(game/'render-core/src')
    assert active<=controls.faults.keys(),active-controls.faults.keys()
    log = run(*cmd.split(), cwd=game, label='adapter.log')
    assert controls.outcomes(stock_log)==controls.outcomes(log)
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
    assert active|exports==controls.faults.keys(),(active|exports)^controls.faults.keys()
    adapted = exercise(game, work, 'adapted')
    assert adapted==stock,(adapted,stock)
    via_public={'rc_spatial_bound','rc_spatial_publish','rc_spatial_subscribers'}
    import observed
    assert observed.focused<=active
    signals=observed.compare(work,game,rust/'game')
    refused,replaced,shadows=controls.witnesses(run,work,log,stock_log,game,rust/'game',active-observed.focused-via_public)
    for name in observed.focused:
        replaced[name]=refused[name]=shadows[name]='oracle/adapter/observed.rs'
    for name in sorted(via_public):
        assert 'BYPASSED '+name in run(work/'adapted',mode=name,fail=True)
        assert 'REPLACED '+name in run(work/'adapted',mode='replace_'+name,fail=True)
        assert 'retry ok' in run(work/'stock',mode='replace_'+name)
        replaced[name]=refused[name]=shadows[name]='oracle/adapter/retirement.rs'
    assert active==shadows.keys()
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
        assert 'REPLACED '+name in run(exe, mode='replace_'+name,fail=True),name
        replaced[name]=refused[name]='oracle/adapter/probe.rs'
    report = dict(retirement=stock.splitlines(),command=cmd, archive_sha256=digest, programs=programs,
                  packages=packages, cases=cases, refused_bypasses=refused,
                  adapter_entries=sorted(active),refused_replacements=replaced,
                  observed=signals,stock_controls=shadows, matched_stock_outcomes=sum(controls.outcomes(log).values()),
                  joined={key:build[key] for key in ('sha256','native64','wasm32')})
    (work/'report.json').write_text(json.dumps(report, indent=2)+'\n')
    print('Refused', len(refused), 'early returns', flush=True)
    path = group/'evidence.json'
    evidence = json.loads(path.read_text())
    assert evidence["source_sha256"]==source_hash==hashlib.sha256(source(group).encode()).hexdigest()
    evidence['rungs']['3'] = report
    path.write_text(json.dumps(evidence, indent=2)+'\n')


if __name__ == '__main__':
    main()

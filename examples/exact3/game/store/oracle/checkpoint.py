"""Reuse a successful local joined build for ledger and Rust case changes only."""
import hashlib
import json
import os
from pathlib import Path
import subprocess

from cases import binaries
from groups import joined_report


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def inputs(lane):
    # Only ownership, per-case test plans and ledger claims may change.
    files = sorted(p for p in Path('.').rglob('*') if p.is_file()
                   and p.suffix in ('.lsrk','.rs','.py','.js','.sh','.toml','.lock','.csv','.tsv','.txt')
                   and p.name not in ('coverage.csv','GROUPS.tsv','cases.tsv','SEAMS.tsv','NEEDS.tsv'))
    files += sorted(Path('.').glob('*/checks.json'))
    files.extend([Path('base/component-audit.json'), Path('oracle/verified-faults.json'), Path('shared/groups/callbacks-audit.json'),
                  Path('shared/groups/operations-audit.json'), Path('index/oracle/edits-audit.json')])
    result = {str(p): digest(p) for p in files}
    rust = lane/'rust/game'
    for path in sorted(rust.rglob('*')):
        if path.is_file() and path.suffix in ('.rs', '.toml', '.lock'):
            result['game/'+str(path.relative_to(rust))] = digest(path)
    for name in ('LASER','LASER_LEAN_CHECK'):
        result[name] = digest(Path(os.environ[name]))
    return result


def build_key(lane, work):
    log = work/'integrated.log'
    return dict(inputs=inputs(lane), log=digest(log),
                programs={name:digest(p) for name,p in binaries(log.read_text()).items()})


def save(lane, work, report):
    assert not report['failures'] and all(v['check']=='passed' for v in report['groups'].values())
    key = build_key(lane, work)
    key['report'] = report
    (work/'checkpoint.json').write_text(json.dumps(key))


def check():
    import run
    prior = json.loads((run.work/'checkpoint.json').read_text())
    report = prior.pop('report')
    saved = prior.pop('case_results', {})
    for key in ('compiler_pin','rust_pin','host'):
        assert report[key] == run.report[key], key
    assert report['rustc'] == run.run('rustc','--version').strip()
    assert report['base_snapshots'] == run.verify_snapshots()
    assert prior == build_key(run.lane,run.work), 'Build inputs changed. Run ./check.sh'
    writers = run.manifest(report)
    paths = run.sources(writers)
    assert run.digest(run.join(p for p in paths if str(p) not in run.NATIVE)) == report['source_sha256']
    assert writers.keys() == report['groups'].keys()
    print('Reusing verified K, mutations and Cargo builds. Replaying the group cases.', flush=True)
    for group, info in writers.items():
        old = report['groups'][group]
        assert info['sources'] == old['sources'] and old['check'] == 'passed'
        assert info['files'] == old['files'] and info['rust_lines'] == old['rust_lines']
        old.update(info)
    fresh = run.work/'combined.json'
    # These cases ran on the same verified binaries. Include the exact
    # ledger too, so broadening a claim always exercises its case plan.
    reusable = {}
    keys = {}
    for group in writers:
        plan = Path(group)/'oracle/cases.tsv'
        if plan.exists():
            key = [digest(plan), digest(Path(group)/'coverage.csv')]
            keys[group] = key
            if saved.get(group, {}).get('key') == key:
                reusable[group] = saved[group]['result']
    # A clean run supplies the group reports before recording the group
    # invocations. Retain that boundary so the same inputs write the same
    # evidence. The root report retains the complete section command log.
    commands = {k:v for k,v in report['commands'].items() if k != 'sections'}
    fresh.write_text(json.dumps(dict(report, commands=commands, verified_cases=reusable)))
    for group in writers:
        subprocess.run(['./check.sh','--joined',fresh], cwd=Path(group).resolve(),check=True)
    passed = {}
    for group, key in keys.items():
        result = json.loads(joined_report(group).read_text())['rung3']['case_replay']
        assert result['plan_sha256'] == key[0]
        passed[group] = dict(key=key, result=result)
    (run.work/'checkpoint.json').write_text(json.dumps(dict(prior,report=report,case_results=passed)))
    Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')


if __name__ == '__main__':
    check()

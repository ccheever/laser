"""Build the lead's production graph without writing another group's files."""
import json
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path
from probe import compare, replacements

group = Path(__file__).resolve().parents[1]
root = group.parent
sys.path[:0] = [str(root/'oracle'), str(root/'oracle/adapter')]
import join
import overlay

target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
rust = Path(os.environ['RUST_TREE']).resolve()
laser = os.environ['LASER']
work = Path(tempfile.mkdtemp(prefix='values-joined.', dir=target))
os.environ['TMPDIR'] = str(work)
print('Integration in', work, flush=True)


def run(*args, cwd=work, label=None):
    process = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if label:
        (work/label).write_text(process.stdout)
    if process.returncode:
        raise SystemExit(process.stdout[-4000:])
    return process.stdout


def build():
    join.work = work
    graph = join.join(join.manifest()[0])
    import bypass
    bypass.replacements.update(replacements)
    tree, archive = overlay.prepare(run, work, rust, target, laser, trace=True)
    os.environ['CARGO_TARGET_DIR'] = str(work/'adapter-target')
    print('Running the original test binaries', flush=True)
    command = 'cargo test --offline --locked --no-fail-fast -p exact-game-render-core -p exact-game-2d -- --test-threads=2'
    log = run(*command.split(), cwd=tree/'game', label='adapter.log')
    report = dict(archive_sha256=archive, command=command, joined=graph['sha256'])
    return tree, log, report


def collect(tree, log, report):
    programs = re.findall(r'^test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',log,re.M)
    packages = {k: dict(passed=0,ignored=0) for k in ('exact_game_render_core','exact_game_2d')}
    for line in log.splitlines():
        if 'Running unittests' in line or 'Doc-tests ' in line:
            current = next(key for key in packages if key in line)
        result = re.match(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',line)
        if result:
            packages[current]['passed'] += int(result[1])
            packages[current]['ignored'] += int(result[2])
    assert all(p['passed'] for p in packages.values()) and 'Doc-tests' in log
    cases = {}
    for group_name in ('view','fallback_contract','rig','rig_fixes','refusal_wire'):
        src = 'src' if group_name=='view' else 'tests'
        source=Path('game/render-core')/src/(group_name+'.rs')
        original=(rust/source).read_bytes()
        actual=(tree/source).read_bytes()
        if src=='tests':
            assert original==actual
        else:
            assert original[original.index(b'mod tests {'):]==actual[actual.index(b'mod tests {'):]
        cases[group_name]=sorted(re.findall(r'^test '+group_name+r'::([\w:]+) \.\.\. ok$',log,re.M))
        assert len(cases[group_name])==original.count(b'#[test]')>0, group_name
    replay='cargo test --offline --locked -p exact-game-render-core --test suite fallback_contract:: -- --show-output --test-threads=1'
    gpu=run(*replay.split(),cwd=tree/'game',label='fallback.log')
    assert 'NOT RUN:' not in gpu and 'ADAPTER:' in gpu
    assert sorted(re.findall(r'^test fallback_contract::(\w+) \.\.\. ok$',gpu,re.M))==cases['fallback_contract']
    report.update(programs=len(programs),packages=packages,cases=cases,readback_command=replay,
                  device_opens=gpu.count('ADAPTER:'),dependent='exact-game-2d')
    print('Original tests',packages,flush=True)
    report['probes']=compare(run,work,rust,tree,target)
    return report


if __name__ == '__main__':
    evidence=group/'evidence.json'
    data=json.loads(evidence.read_text())
    data['rungs']['3']=collect(*build())
    evidence.write_text(json.dumps(data,indent=2)+'\n')

"""One reproducible lead check. All generated K, workspaces and ABI files are disposable."""
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys
import tempfile

import replay

root = Path.cwd()
laser = os.environ['LASER']
work = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'loop'
case_filters = ['hourly::pool_tests::'] + [
    'hourly::schedule::checks::' + name + '::'
    for name in ('resource_tests', 'platform_tests', 'tests', 'warm_tests')
]
cargo = ['cargo', 'test', '--offline', '--locked', '-p', 'exact-loop', '--lib', '--']
impl = Path('schedule/admission.lsrk')
vectors = Path('oracle/vectors.jsonl')


def run(args, cwd=root, env=None, reject=False):
    p = subprocess.run(args, cwd=cwd, env=env, encoding='utf8',
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if bool(p.returncode) != reject:
        print(p.stdout[-3500:], flush=True)
        raise RuntimeError(f"unexpected exit {p.returncode} for {args}")
    return p.stdout


def exercise(directory, source, cases, reject=False):
    target = directory / 'replay.lsrk'
    target.write_text(source + '\n' + '\n'.join(replay.tests(cases)) + '\n')
    result = json.loads(run([laser, 'test', target, '--json'], reject=reject))
    if reject:
        assert result['failed'] > 0 and not result['ok']
    else:
        assert result['ok'] and result['passed'] and len(result['arms']) == 3
    return result


def stage(directory):
    shutil.copy('types.lsrk', directory)
    shutil.copy(impl, directory)


def test_count(log):
    return int(re.search(r'test result: ok\. (\d+) passed', log)[1])


def main():
    directory = work / 'k'
    directory.mkdir(exist_ok=True)
    stage(directory)
    source = impl.read_text()
    if sys.argv[1:] == ['fault']:
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp)
            stage(path)
            exercise(path, source, replay.load([vectors]))
        return
    assert sys.argv[1:] == []
    tree = Path(os.environ['RUST_TREE']).resolve()
    pin = os.environ.get('EXACT3_PIN')
    if (tree / '.git').exists():
        pin = run(['git', 'rev-parse', 'HEAD'], cwd=tree).strip()
    compiler = os.environ.get('K_PIN') or os.environ['LASER_PIN']
    assert pin and compiler
    evidence = dict(exact3=pin, laser=compiler, rustc=run(['rustc', '--version']).strip(),
                    host=platform.platform(), group='schedule', passed=False)
    evidence_path = root / 'evidence.json'
    try:
        version = Path('vendor/base/SNAPSHOT').read_text().strip()
        for path in Path('vendor/base').rglob('*.lsrk'):
            original = Path('../base/snapshot') / version / path.relative_to('vendor/base')
            assert original.read_bytes() == path.read_bytes(), path
        print('base snapshot', version, flush=True)
        abi = directory / 'abi'
        if abi.exists():
            shutil.rmtree(abi)
        build = [laser, 'build', 'admission.lsrk', '--release', '--lean', '--emit-abi', 'abi',
                 '--static-lib', 'libschedule.a', '--json']
        result = json.loads(run(build, cwd=directory))
        assert result['ok'] and result['verification_mode'] == 'lean4'
        evidence['rung1'] = dict(command='laser ' + ' '.join(build[1:]),
                                 approved=result['lean_approved'],
                                 residual=result['lean_total'] - result['lean_approved'])
        print(evidence['rung1'], flush=True)
        overlay = work / 'capture'
        fresh = work / 'calls.jsonl'
        fresh.write_text('')
        run([sys.executable, 'oracle/overlay.py', overlay])
        capture = cargo + case_filters + ['hourly::schedule::loop_boundaries', '--test-threads=1']
        count = test_count(run(capture, cwd=overlay, env=dict(os.environ, LOOP_LOG=str(fresh))))
        cases = replay.load([vectors, fresh])
        result = exercise(directory, source, cases)
        changed = source.replace('cost+=as_u64(jobs.len/9)*100', 'cost+=as_u64(jobs.len/9)*99')
        assert changed != source
        fault = exercise(directory, changed, replay.load([vectors]), reject=True)
        evidence['rung2'] = dict(capture=' '.join(capture), rust_tests=count,
                                 fresh=len(fresh.read_text().splitlines()),
                                 distinct=len(cases), command='laser test replay.lsrk --json',
                                 tests=result['passed'], arms=result['arms'],
                                 rejected=dict(extra_visits=fault['failed']))
        print(evidence['rung2'], flush=True)
        evidence['rung3'] = dict(claimed=False, reason='No dependent crate at this pin')
        evidence['passed'] = True
    finally:
        evidence_path.write_text(json.dumps(evidence, indent=2) + '\n')


if __name__ == '__main__':
    main()

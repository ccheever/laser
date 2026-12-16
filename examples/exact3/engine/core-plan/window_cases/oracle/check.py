"""One group check, run from the core-plan directory via check.sh."""
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys
import zlib

from frames import windows
from observe import install

PORT = Path.cwd()
GROUP = PORT / 'window_cases'
ORACLE = GROUP / 'oracle'
TARGET = Path(os.environ['CARGO_TARGET_DIR']).resolve()
WORK = TARGET / 'window_cases'
WORK.mkdir(parents=True, exist_ok=True)
RUST = Path(os.environ['RUST_TREE']).resolve()
LASER = os.environ['LASER']
sys.path[:0] = [str(PORT / 'oracle'), str(PORT)]
from pins import pins
import parity_report

identity = pins(RUST, LASER)
rungs = {str(i): [] for i in range(1, 4)}
evidence = dict(**identity, rungs=rungs)
appkit = PORT / 'session/oracle/appkit_host.py'
cargo = ['cargo', 'test', '--offline', '--locked', '--no-fail-fast', '-p', 'exact-core-plan']


def label(s):
    for path, variable in [(WORK, 'BUILD'), (RUST, 'RUST_TREE'), (PORT, 'PORT'),
                           (TARGET, 'CARGO_TARGET_DIR'), (LASER, 'LASER')]:
        s = s.replace(str(path), '$' + variable)
    return s


def run(rung, *cmd, cwd=None, env=None, log=None, expect=0, **info):
    if cwd is None: cwd = WORK
    command = label(shlex.join(list(map(str, cmd))))
    print(command, flush=True)
    proc = subprocess.run(cmd, cwd=cwd, env=env, text=True, stdout=subprocess.PIPE,
                          stderr=subprocess.STDOUT)
    out = proc.stdout
    if log:
        (WORK / log).write_text(out)
    return result(rung, cmd, cwd, out, proc.returncode, expect, **info)


def result(rung, cmd, cwd, out, code, expect, **info):
    command = label(shlex.join(list(map(str, cmd))))
    step = dict(command=command, cwd=label(str(cwd)), exit=code, **info)
    if rung:
        rungs[str(rung)].append(step)
    match = re.search(r'(\d+)/(\d+) (?:sites Lean-certified|CheckIr sites approved by Lean)|LEAN (\d+)/(\d+)', out)
    if match:
        good, total = [int(x) for x in match.groups() if x]
        step.update(lean_approved=good, lean_residual=total-good)
    if cmd[:2] == (LASER, 'test'):
        passed, total = parity_report.counts(out, code, cwd, cmd[2])
        step.update(passed=passed, tests=total, failed=total-passed)
        print(f'{passed}/{total} passed', flush=True)
    if cmd[0] == 'cargo':
        rows = re.findall(r'^test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;', out, re.M)
        counts = [sum(int(v[i]) for v in rows) for i in range(3)]
        step.update(zip(['passed', 'failed', 'ignored'], counts))
        print(counts, flush=True)
    if expect is not None and code != expect:
        step['diagnostic'] = label(out[-1200:])
        print(out[-1800:])
        raise RuntimeError(command)
    return out


def probe(mode, filters):
    dest = WORK / 'probe'
    plans = WORK / 'plans'
    plans.mkdir(exist_ok=True)
    env = dict(os.environ, CP_LIST_VECTORS=str(plans), CARGO_PROFILE_TEST_DEBUG='0',
               CARGO_TARGET_DIR=str(WORK / 'probe-target'))
    if mode == 'appkit':
        env.update(RUSTC_WORKSPACE_WRAPPER=str(appkit))
    return run(2, *cargo, '--lib', '--test', 'hello', '--', '--test-threads=1',
               '--nocapture', *filters, cwd=dest, env=env, log=mode+'.log', configuration=mode)


def portable(name, code, **info):
    path = name + '.lsrk'
    (WORK / path).write_text(code)
    verified = run(1, LASER, 'verify', path, '--lean')
    assert 'LEAN CHECKED' in verified
    run(2, LASER, 'test', path, '--json', '--pilot-fuel', '4000000000',
        '--native-timeout-ms', '3600000', log=name+'.json', **info)
    total = rungs['2'][-1]['tests']
    run(1, LASER, 'build', path, '--release', '--lean', '--target=wasm32',
        '--wasm-ld-arg', '-zstack-size=2097152', '-o', name + '.wasm')
    log = run(2, 'node', PORT / 'lists/oracle/wasm.js', name + '.wasm', target='wasm32')
    assert log.strip() == f'{total} tests passed'
    rungs['2'][-1]['passed'] = total


def vectors(name, data):
    dest = ORACLE / name
    if '--record' in sys.argv:
        dest.write_bytes(zlib.compress(data, 9))
    assert zlib.decompress(dest.read_bytes()) == data, name
    evidence[name] = dict(sha256=hashlib.sha256(data).hexdigest(), bytes=len(data))


def compact(output):
    rows = [r for r in windows(output) if 'a_measured_zero_height_gap_' in r[0]]
    bands = [a for _, a, _ in rows if a[7] == 0x4064000000000000 and a[8] == a[9] == 0]
    assert len(bands) == 72
    for args in bands:
        assert args[2] == 200 and next(args[i+1:i+3] for i in range(12, len(args), 3)
                                       if args[i] > 100) == (0, 1)
    return rows


def harvest():
    from corpus import FILTERS, collect
    install(RUST, WORK / 'probe')
    logs = dict(appkit=probe('appkit', [FILTERS[0], 'cp_window_cases_boundaries']),
                default=probe('default', FILTERS))
    vectors('compact.z', json.dumps(compact(logs['appkit'])).encode())
    collect(logs, WORK, RUST, evidence, vectors)


def main():
    import adapter
    import corpus
    import integration
    import replays

    if sys.argv[1:] not in ([], ['--record'], ['portable']):
        raise SystemExit('usage: check.sh [portable|bench|--record]')
    shutil.copyfile('types.lsrk', WORK / 'types.lsrk')
    if 'portable' not in sys.argv:
        harvest()
    replays.replay(portable)
    replays.mutations(WORK, run, LASER, rungs['2'])
    if 'portable' in sys.argv:
        return
    cases, _, _ = corpus.inputs()
    adapter.libraries(WORK, run, LASER)
    ok = integration.check(WORK, RUST, TARGET, run, cargo, cases, rungs, appkit)
    evidence['integrated'] = ok
    if not ok:
        evidence['failure'] = [dict(command=row['command'], diagnostics=row['diagnostics'])
                               for row in rungs['3'] if row['exit']]
        raise SystemExit('Integration failed. See evidence.json and the complete logs in $CARGO_TARGET_DIR/window_cases.')


if __name__ == '__main__':
    if sys.argv[1:] == ['bench']:
        from window_bench import bench
        WORK = WORK / 'timing'
        WORK.mkdir(exist_ok=True)
        bench(WORK, GROUP, LASER, run, identity)
        sys.exit()
    try:
        main()
    finally:
        destination = WORK / 'portable.json' if 'portable' in sys.argv else GROUP / 'evidence.json'
        destination.write_text(json.dumps(evidence, indent=2) + '\n')

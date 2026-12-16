"""One reproducible lead check. All generated K, workspaces and ABI files are disposable."""
import csv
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
import faults
import joined
import collections
import hashlib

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


def cargo_env(kind, **extra):
    # All three workspaces have the same Cargo package ID and source-relative
    # paths. A shared target can silently run the preceding overlay's binary.
    # The stock hourly runner checks the actual free space on the repo volume.
    if kind in ('stock', 'capture', 'adapter') and os.environ.get('LOOP_FIXTURE_DIR'):
        extra['TMPDIR'] = str(Path(os.environ['LOOP_FIXTURE_DIR']).resolve(strict=True))
    return dict(os.environ, CARGO_TARGET_DIR=str(work / 'targets' / kind),
                CARGO_PROFILE_TEST_DEBUG='0', **extra)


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
        # Update 7: an entry error leaves failed at 0. Require the one entry complete.
        assert result['entry_errors'] == 0 and [e['path'].rsplit('/', 1)[-1] for e in result['entries']] == ['replay.lsrk'] and result['entries'][0]['status'] == 'complete', result['entries']
        assert len(result['entries'][0]['tests']) == result['passed'] and all(t['status'] == 'passed' for t in result['entries'][0]['tests'])
    return result


def stage(directory):
    shutil.copy('types.lsrk', directory)
    shutil.copy(impl, directory)


def test_count(log):
    return int(re.search(r'test result: ok\. (\d+) passed', log)[1])


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def dependencies():
    base = Path('../base/snapshot')
    version = Path('vendor/base/SNAPSHOT').read_text().strip()
    for path in sorted(Path('vendor/base').rglob('*.lsrk')):
        original = base / version / path.relative_to('vendor/base')
        assert original.read_bytes() == path.read_bytes(), path
        print(path, 'snapshot', version)
    piece = Path('../piece-table')
    local = Path('vendor/piece_table')
    assert {p.name for p in piece.glob('*.lsrk')} == {p.name for p in local.glob('*.lsrk')}
    for path in sorted(local.glob('*.lsrk')):
        assert path.read_bytes() == (piece/path.name).read_bytes(), path
    assert (piece/'vendor/toml/reader.lsrk').read_bytes() == Path('vendor/base/toml/reader.lsrk').read_bytes()
    assert digest(Path('types.lsrk')) in Path('PLAN.md').read_text()
    return version


def inventory():
    tree = Path(os.environ['RUST_TREE']).resolve()
    seen, groups, strongest = set(), set(), {}
    # The lead's ledger holds schedule and every group without its own.
    with Path('coverage.csv').open() as f:
        top = list(csv.DictReader(f))
    claimed = set()
    with Path('GROUPS.tsv').open() as stream:
        for group in csv.DictReader(stream, delimiter='\t'):
            key = group['group']
            assert key not in groups
            assert set(group['needs'].split(',')) <= groups | {'-'}
            groups.add(key)
            owned = group['paths'].split(',')
            for name in owned:
                assert name not in seen, name
                seen.add(name)
            ledger = Path(key)/'coverage.csv'
            own = key == 'units' or (key != 'schedule' and ledger.exists())
            if own:
                assert not {r['rust_path'] for r in top} & set(owned), (key, 'rows in both ledgers')
                with ledger.open() as f:
                    rows = list(csv.DictReader(f))
            else:
                ledger = Path('coverage.csv')
                rows = [r for r in top if r['rust_path'] in owned]
            covered = set()
            for row in rows:
                name = row['rust_path']
                assert name in owned and name not in covered, (ledger, name)
                covered.add(name)
                assert int(row['rust_lines']) == len((tree / name).read_bytes().splitlines()), name
                rung = int(row['rung'])
                assert 0 <= rung <= 4, (ledger, name, rung)
                strongest[name] = max(strongest.get(name,0),rung)
            if not own or key == 'units':
                assert covered == set(owned), (ledger, set(owned)-covered)
            if not own:
                claimed |= covered
    assert claimed == {r['rust_path'] for r in top}, 'top-level rows outside their groups'
    assert seen == {p.relative_to(tree).as_posix() for p in (tree / 'loop').rglob('*.rs')}
    def totals(paths):
        return dict(files=len(paths),lines=sum(len((tree/name).read_bytes().splitlines()) for name in paths))
    by_rung = {str(r): totals([p for p,v in strongest.items() if v==r]) for r in range(5)}
    cmd = ['cargo', 'metadata', '--offline', '--locked', '--no-deps', '--format-version', '1']
    output = run(cmd, cwd=tree, env=cargo_env('stock'))
    metadata, = [json.loads(line) for line in output.splitlines() if line.startswith('{')]
    dependents = [p['name'] for p in metadata['packages']
                  if any(d['name'] == 'exact-loop' for d in p['dependencies'])]
    return dict(command=' '.join(cmd), groups=len(groups), files=len(seen),
                lines=sum(len((tree / name).read_bytes().splitlines()) for name in seen),
                coverage=by_rung, unreported=totals(seen-strongest.keys()), dependents=dependents)


def audit_record():
    # The full mutation tool is an independent sweep. Validate its saved
    # source locations and reasons separately from the fresh seeded tests.
    with Path('oracle/kmutate.tsv').open() as stream:
        rows = list(csv.DictReader(stream, delimiter='\t'))
    with Path('mutation-survivors.tsv').open() as stream:
        reasons = list(csv.DictReader(stream, delimiter='\t'))
    source = impl.read_text().splitlines()
    for row in rows:
        assert row['file'] == str(impl)
        assert source[int(row['line'])-1].strip().startswith(row['source'])
        assert row['result'] in ('refused', 'SURVIVED')
    def key(r):
        return r['file'], r['line'], r['was'], r['became']
    actual = [key(r) for r in rows if r['result'] == 'SURVIVED']
    assert rows and actual == [key(r) for r in reasons if r['reason'].strip()]
    return dict(command="kmutate schedule/admission.lsrk --root . --run 'bash check.sh fault' "
                        "--max 500 --jobs 2 --timeout 40",
                source='oracle/kmutate.tsv', seeded=len(rows), refused=len(rows)-len(actual),
                explained=len(actual), timed_out=0)


def versions():
    tree = Path(os.environ['RUST_TREE']).resolve()
    pin = os.environ.get('EXACT3_PIN')
    if (tree / '.git').exists():
        pin = run(['git', 'rev-parse', 'HEAD'], cwd=tree).strip()
    compiler = os.environ.get('K_PIN') or os.environ['LASER_PIN']
    assert pin and compiler
    return dict(exact3=pin, laser=compiler, rustc=run(['rustc', '--version']).strip(),
                host=platform.platform(), group='schedule', passed=False,
                source_sha256=digest(impl), vectors_sha256=digest(vectors))


def build_k(directory):
    stage(directory)
    builds = {}
    for kind, args in [
        ('native', ['--emit-abi', 'abi', '--static-lib', 'libschedule.a']),
        ('wasm32', ['--target=wasm32', '-o', 'schedule.wasm']),
    ]:
        build = [laser, 'build', 'admission.lsrk', '--release', '--lean', *args, '--json']
        result = json.loads(run(build, cwd=directory))
        assert result['ok'] and result['verification_mode'] == 'lean4'
        builds[kind] = dict(command='laser ' + ' '.join(build[1:]),
                            approved=result['lean_approved'],
                            residual=result['lean_total'] - result['lean_approved'])
    return builds


def driver(directory, mode):
    overlay = work / 'release'
    run([sys.executable, 'oracle/overlay.py', overlay, 'bench'])
    examples = overlay / 'loop/examples'
    examples.mkdir(exist_ok=True)
    shutil.copy('oracle/bench.rs', examples / 'lo_test.rs')
    shutil.copy('oracle/adapter/pack.rs', examples)
    shutil.copy(directory / 'abi/admission.rs', examples)
    cmd = ['cargo', 'rustc', '--offline', '--locked', '--release', '-p', 'exact-loop',
           '--example', 'lo_test', '--message-format=json', '--', '-L', str(directory),
           '-lstatic=schedule']
    messages = run(cmd, cwd=overlay, env=cargo_env('release'))
    binary, = [msg['executable'] for msg in
               (json.loads(s) for s in messages.splitlines() if s.startswith('{'))
               if msg.get('target', {}).get('name') == 'lo_test' and msg.get('executable')]
    output = run([binary, mode])
    if mode == 'bench':
        (root / 'oracle/bench.csv').write_text(output)
        print(output, end='')
        return
    comparisons = int(output)
    assert comparisons >= 1_000_000
    return dict(command=' '.join(cmd[:-2] + ['$K_BUILD', cmd[-1]]) + ' && lo_test compare',
                iterations=comparisons, entries=['slots', 'limit', 'reserved', 'probes',
                                                 'next', 'dependencies'])


def cases(log):
    names = re.findall(r'^test (hourly::\S+) \.\.\. ok$', log, re.M)
    assert names and len(names) == test_count(log)
    return sorted(names)


def rust_vectors(evidence):
    tree = Path(os.environ['RUST_TREE']).resolve()
    selected = case_filters + ['--test-threads=1']
    stock = cases(run(cargo + selected, cwd=tree, env=cargo_env('stock')))
    print('Stock cases', len(stock), flush=True)
    evidence['stock'] = dict(command=' '.join(cargo + selected), tests=len(stock), cases=stock)
    overlay = work / 'capture'
    fresh = work / 'calls.jsonl'
    fresh.write_text('')
    run([sys.executable, 'oracle/overlay.py', overlay])
    more = ['hourly::schedule::loop_boundaries', 'hourly::schedule::loop_frozen']
    capture = cargo + more + selected
    observed = cases(run(capture, cwd=overlay, env=cargo_env(
        'capture', LOOP_LOG=str(fresh), LOOP_FROZEN=str(vectors.resolve()))))
    assert observed == sorted(stock + more)
    evidence['capture'] = dict(command=' '.join(capture), tests=len(observed),
                               frozen=len(vectors.read_text().splitlines()),
                               fresh=len(fresh.read_text().splitlines()))
    print('Rust oracle', evidence['capture'], flush=True)
    return fresh


def replay_k(directory, fresh):
    rows = replay.load([vectors, fresh])
    result = exercise(directory, impl.read_text(), rows)
    wasm = int(run(['node', 'oracle/wasm.js', directory / 'schedule.wasm', vectors, fresh]))
    assert wasm == sum(len(p.read_text().splitlines()) for p in (vectors, fresh))
    return dict(distinct=len(rows), kinds=collections.Counter(row[0] for row in rows),
                command='laser test replay.lsrk --json', tests=result['passed'],
                arms=result['arms'], wasm_calls=wasm,
                wasm_command='node oracle/wasm.js schedule.wasm oracle/vectors.jsonl calls.jsonl')


def integrate(directory, stock):
    overlay = work / 'adapter'
    run([sys.executable, 'oracle/overlay.py', overlay, 'adapter'])
    run([sys.executable, 'oracle/adapter/install.py', overlay, directory, 'abi'])
    for name in ['pool_tests.rs', 'schedule_tests.rs']:
        f = Path('loop/src/hourly') / name
        assert digest(overlay / f) == digest(Path(os.environ['RUST_TREE']) / f)
    trace = work / 'calls.tsv'
    trace.write_text('')
    contract = 'hourly::schedule::loop_adapter_contract'
    args = cargo + case_filters + [contract, '--test-threads=1']
    log = run(args, cwd=overlay, env=cargo_env('adapter', LOOP_LOG=str(trace)))
    assert cases(log) == sorted(stock + [contract])
    counts = collections.defaultdict(collections.Counter)
    for line in trace.read_text().splitlines():
        case, entry = line.split('\t')
        counts[case][entry] += 1
    assert sum(counts[name]['next'] for name in stock) > 0
    assert sum(counts[name]['dependencies'] for name in stock) > 0
    binary = overlay / re.search(r'Running unittests src/lib.rs \((.+)\)', log)[1]
    related = ['hourly::schedule::checks::replay::' + name for name in (
        'replay_admission_bounds_candidate_visits',
        'replay_refuses_an_unsatisfiable_prerequisite_list')]
    extra = ['--exact', *related, '--test-threads=1']
    assert cases(run([binary, *extra], cwd=overlay)) == sorted(related)
    denied = []
    for bypass in ('defaults', 'slots', 'limit', 'reserved_simulator_slots',
                   'next_counted', 'publisher_dependencies'):
        msg = run([binary, '--exact', contract], cwd=overlay,
                  env=dict(os.environ, LOOP_BYPASS=bypass), reject=True)
        assert f'test {contract} ... FAILED' in msg
        denied.append(bypass)
    return dict(claimed=False, reason='Group tests only. No dependent crate at this pin.',
                command=' '.join(args), assigned_passed=len(stock), contract=contract,
                additional_command='exact_loop_tests ' + ' '.join(extra),
                additional_passed=len(related), completed_calls=counts,
                bypass_command='LOOP_BYPASS=$ENTRY exact_loop_tests --exact ' + contract,
                bypasses_rejected=denied)


def main():
    if not __debug__:
        raise RuntimeError('Check assertions must be enabled')
    if sys.argv[1:] == ['fault']:
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp)
            stage(path)
            run([laser, 'build', 'admission.lsrk', '--lean', '--dev', '--target=wasm32',
                 '-o', 'fault.wasm'], cwd=path)
            run(['node', 'oracle/wasm.js', path / 'fault.wasm', vectors])
        return
    if sys.argv[1:] == ['build']:
        # The fleet's joined measure: K only, native and wasm32 with Lean.
        work.mkdir(parents=True, exist_ok=True)
        report = joined.build(run, work)
        print(json.dumps({k: v for k, v in report.items() if k not in ('groups', 'shared', 'base')}, indent=1))
        print('Joined build passed:', ', '.join(report['groups']))
        return
    assert sys.argv[1:] in ([], ['bench'])
    evidence = versions()
    # Use a fresh ABI directory so a failed compile cannot leave usable old bindings.
    with tempfile.TemporaryDirectory(dir=work) as temp:
        directory = Path(temp)
        if sys.argv[1:]:
            build_k(directory)
            driver(directory, 'bench')
            return
        try:
            evidence['inventory'] = inventory()
            evidence['prior_sweep'] = audit_record()
            evidence['base'] = dependencies()
            evidence['rung1'] = build_k(directory)
            print(evidence['rung1'], flush=True)
            fresh = rust_vectors(evidence)
            evidence['rung2'] = replay_k(directory, fresh)
            print(evidence['rung2'], flush=True)
            evidence['rung2']['generated'] = driver(directory, 'compare')
            evidence['rung2']['rejected'] = faults.check(run, laser, impl.read_text(), vectors)
            evidence['rung2']['mutation_command'] = 'lean wasm32 build then node oracle/wasm.js fault.wasm oracle/vectors.jsonl'
            evidence['rung3'] = integrate(directory, evidence['stock']['cases'])
            joined.combined(run, evidence, work)
            evidence['passed'] = True
            print('All group checks passed.')
        except Exception as exc:
            evidence['failure'] = str(exc)
            raise
        finally:
            (root / 'evidence.json').write_text(json.dumps(evidence, indent=2) + '\n')


if __name__ == '__main__':
    main()

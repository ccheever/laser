"""Build a joined K store and exercise it against the pinned Rust crate."""
import csv
from concurrent.futures import ThreadPoolExecutor
import hashlib
import faults
import json
from test_report import test_arguments, complete
import os
import platform
import re
import shlex
import shutil
import statistics
import struct
import subprocess
import sys
from pathlib import Path
from base.harvest import prepare
from extra import vectors
from dependencies import verify_snapshots
from owners import check_owner
from shared import exercise_shared, check_place, check_callbacks
from records import joined_fragment, stage, exercise, replay_graph
from groups import manifest, group_checks, sources, combined, NATIVE
from adapter.integrate import integrated

lane = Path(os.environ['LANE_ROOT'])
scratch = lane / 'scratch'
work = scratch / ('store-benchmark' if sys.argv[1:] == ['bench'] else 'store-joined-check')
laser = os.environ['LASER']
cargo = ['--manifest-path', 'oracle/Cargo.toml', '--locked', '--offline']
oracle = Path('oracle/base')
report = dict(rust_pin=os.environ['EXACT3_PIN'],
              compiler_pin=os.environ.get('K_PIN') or os.environ['LASER_PIN'],
              host=platform.platform(), command='./check.sh', failures=[])
steps = {}
phase = 'setup'


def run(*args, reject=False, cwd=None, bucket=None):
    args = test_arguments(args)
    cmd = shlex.join(list(map(str, args))).replace(laser, '$LASER').replace(str(lane), '$LANE_ROOT')
    if cwd:
        cmd = 'cd ' + str(cwd).replace(str(lane), '$LANE_ROOT') + ' && ' + cmd
    steps.setdefault(bucket or phase, []).append(cmd)
    p = subprocess.run(args, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, cwd=cwd)
    if (p.returncode == 0) == reject:
        raise RuntimeError(cmd + '\n' + p.stdout)
    complete(args, p.stdout, p.returncode, reject=reject)
    return p.stdout


def digest(data):
    return hashlib.sha256(data.encode()).hexdigest()


def join(paths):
    return '\n'.join(joined_fragment(Path(path)) for path in paths)


def generate(csv_text):
    vectors = {}
    for key, *words in csv.reader(csv_text.splitlines()):
        vectors.setdefault(key, []).append(struct.pack('<' + 'I' * len(words), *map(int, words)))
    tests = {}
    for key, rows in vectors.items():
        assert key=='walk' or len(set(map(len, rows))) == 1
        payload = ''.join('\\x%02x' % byte for byte in b''.join(rows))
        tests[key] = (f'@export_abi\npub fn test_gs_{key}() -> bool:\n'
                      f'\treturn gs_replay_{key}(b"{payload}")\n')
    return tests, {k: len(rows) for k, rows in vectors.items()}


def verify(src, target):
    raw = run(laser, 'verify', src, '--target='+target, '--lean', '--json')
    (work / (src.stem + '-' + target + '.json')).write_text(raw)
    proof = json.loads(raw)
    assert proof['ok'] and proof['lean_certify_ok']
    a, n = proof['lean_approved_sites'], proof['lean_total_sites']
    return dict(approved=a, residual=n-a, functions=proof['total_fns'])


def build(src):
    native = work/'native'
    report['native_imports'] = stage(native, src)
    out = run(laser, 'build', native/src.name, '--release', '--lean', '--emit-abi', work/'abi',
              '--static-lib', work/'libgs.a', '--json')
    assert json.loads(out)['ok']
    os.environ['STORE_BINDINGS'] = str(work/'abi/store.rs')


def benchmark():
    run('cargo', 'rustc', *cargo, '--release', '--bin', 'rounded-bench', '--',
        '-L', 'native='+str(work), '-l', 'static=gs')
    exe = Path(os.environ['CARGO_TARGET_DIR'])/'release/rounded-bench'
    rows = run(exe, 'pair')
    print('rust_ns,k_ns,rust_repeat_ns,checksum\n' + rows)
    pairs = [list(map(int, row.split(','))) for row in rows.splitlines()]
    rss = {}
    for mode in ('rust', 'k'):
        # Both systems run the same benchmark. Their time programs expose
        # peak memory in different units.
        if sys.platform == 'darwin':
            raw = run('/usr/bin/time', '-l', exe, mode)
            rss[mode] = int(re.search(r'(\d+)\s+maximum resident set size', raw)[1])
        else:
            raw = run('/usr/bin/time', '-f', 'peak_kib=%M', exe, mode)
            rss[mode] = int(re.search(r'peak_kib=(\d+)', raw)[1]) * 1024
    med = statistics.median
    result = dict(workload='one million finite rounded keys compared to zero',
                  order='K first on even pairs, after two warmups',
                  columns=['rust_ns', 'k_ns', 'rust_repeat_ns', 'checksum'], samples=pairs,
                  paired_percent=round(100*med(k/r-1 for r,k,_,_ in pairs), 2),
                  control_percent=round(100*med(c/r-1 for r,_,c,_ in pairs), 2),
                  peak_rss_bytes=rss, commands=steps,
                  compiler_pin=report['compiler_pin'], rust_pin=report['rust_pin'],
                  rustc=report['rustc'], host=report['host'],
                  source_sha256=digest((work/'store.lsrk').read_text()))
    Path('bench.json').write_text(json.dumps(result, indent=2)+'\n')
    print(result['paired_percent'], result['control_percent'], rss)


def portable_mutations(production, replay, tests, r2):
    # Only generated replay entries may be omitted. Helpers can have
    # similar names. Test the exact unmutated subset before each family.
    controls = r2['controls'] = []
    families = {}
    entries = re.split(r'(?=^fn )', replay, flags=re.M)
    def keep(entry, key):
        label = re.match(r'fn gs_replay_(\w+)\(', entry)
        return not label or label[1] not in tests or label[1] == key

    # The batch state machine is independent of other K entry points.
    # Its own controls contain that unit plus the shared types. The joined
    # positive run still executes every entry against the whole library.
    from isolate import edit_fixture
    edit_source = Path('index/edits.lsrk').read_text()
    assert production.count(edit_source)==1
    other = production.replace(edit_source+'\n', '', 1)
    assert edit_source not in other
    lines = []
    for path in [oracle/'mutations.tsv', *sorted(Path('.').glob('*/oracle/mutations.tsv'))]:
        lines.extend((path, line) for line in path.read_text().splitlines())
    cases = []
    for plan, line in lines:
        key, name, old, new = line.split('\t')
        if production.count(old) > 1:
            # Two groups use the same loan lookup. Identify the declaration
            # by the group that published this mutation, keeping both callers.
            candidates = [joined_fragment(p) for p in plan.parents[1].glob('*.lsrk')
                          if old in p.read_text()]
            assert len(candidates) == 1 and candidates[0].count(old) == 1, (plan, name)
            old, new = candidates[0], candidates[0].replace(old, new)
        assert production.count(old) == 1, (plan, name, old)
        mutant = work / (name+'.lsrk')
        # Keep the entire production join. Recompile just the replay entry
        # under mutation plus the shared test helpers.
        if key not in families:
            selected = ''.join(e for e in entries if keep(e, key))
            if key == 'idxedits':
                families[key] = edit_fixture()
            else:
                families[key] = other + '\n' + selected + '\n' + tests[key]
            control = work/('control_'+key+'.lsrk')
            control.write_text(families[key])
        assert families[key].count(old) == 1, old
        mutant.write_text(families[key].replace(old, new))
        cases.append((name, mutant))

    reusable = {key for key in families if faults.matches(work/('control_'+key+'.lsrk'), False)}
    cached = {name for name, path in cases if faults.matches(path, True)}
    r2['verified_inputs'] = dict(controls=sorted(reusable), mutations=sorted(cached))
    print('Verified previous executions', len(reusable), 'controls and', len(cached), 'mutants', flush=True)

    def control(key):
        if key in reusable:
            return key
        path = work/('control_'+key+'.lsrk')
        baseline = json.loads(run(laser, 'test', path, '--json', bucket='controls'))
        assert baseline['ok'] and baseline['passed'] == 1, baseline
        return key

    def refuse(case):
        name, mutant = case
        if name in cached:
            return name
        raw_verdict = run(laser, 'test', mutant, '--json', reject=True, bucket='mutants')
        try:
            verdict = json.loads(raw_verdict)
        except ValueError as err:
            raise RuntimeError(f'{name} did not run a replay: {raw_verdict}') from err
        assert verdict['failed'] == 1 and not verdict['ok'], verdict
        return name

    assert len({name for name, _ in cases}) == len(cases)
    with ThreadPoolExecutor(max_workers=2) as pool:
        controls.extend(pool.map(control, families))
        steps.setdefault('controls', []).sort()
        r2['rejected'].extend(pool.map(refuse, cases))
    steps.setdefault('mutants', []).sort()
    print('Mutations', len(r2['rejected']), flush=True)


def check(bench):
    global phase
    phase = 'setup'
    if work.exists():
        shutil.rmtree(work)
    work.mkdir()
    report['base_snapshots'] = verify_snapshots()
    src = work / 'store.lsrk'
    report['rustc'] = run('rustc', '--version').strip()
    writers = manifest(report)
    if not bench:
        report['groups'] = writers
        phase = 'imports'
        report['imports'] = exercise(work, run)
        phase = 'shared'
        report['place'] = check_place(work, run, digest)
        report['callbacks'] = check_callbacks(run)
        from isolate import environment
        from audit import known
        provenance = Path('index/oracle/edits-audit.json')
        audit = json.loads(provenance.read_text())
        assert audit['environment'] == environment(), 'Refresh index/edits.lsrk mutation evidence'
        allowed = known()
        file = 'index/edits.lsrk'
        lines = Path(file).read_text().splitlines()
        assert len(audit['edits']) == 40
        for row in audit['edits']:
            assert lines[int(row['line'])-1].strip()==row['source'] and row['was'] in row['source']
            assert row['result']=='refused' or (row['result']=='SURVIVED' and
                    (file,row['line'],row['was'],row['became']) in allowed)
        report['indexed_edits'] = dict(audit_sha256=faults.sha(provenance),
                seeded=len(audit['edits']), refused=sum(row['result']=='refused' for row in audit['edits']))
        report['shared'] = exercise_shared(work, run, verify, digest)
        phase = 'groups'
        sources(writers)
        failed = group_checks(writers, work, run)
        phase = 'rung1'
        report['joined'] = combined(writers, work, run, verify, digest)
        print('Joined', report['joined'], flush=True)
        if failed:
            raise RuntimeError('Group check failures\n' + '\n'.join(failed))
    production = join(p for p in sources(writers) if p.as_posix() not in NATIVE)
    src.write_text(production)
    if bench:
        phase = 'bench'
        build(src)
        benchmark()
        return
    report['source_sha256'] = digest(production)
    phase = 'oracle'
    os.environ['PAGE_VECTORS'] = str(work/'page.csv')
    os.environ['SLOTS_VECTORS'] = str(work/'slots.csv')
    os.environ['TIE_VECTORS'] = str(work/'ties.csv')
    os.environ['HOLD_VECTORS'] = str(work/'holds.csv')
    prepare(lane, work)
    raw = run('cargo', 'run', *cargo, '--quiet', '--bin', 'store-vectors')
    assert raw == (oracle/'vectors.csv').read_text(), 'Rust answers differ from stored vectors'
    raw += vectors(work, run, cargo)
    (work/'vectors.csv').write_text(raw)
    tests, counts = generate(raw)
    replay = join([oracle/'replay.lsrk', 'oracle/life/replay.lsrk', 'oracle/query/replay.lsrk', 'oracle/holds/advice.lsrk',
                   'oracle/save/replay.lsrk', 'oracle/paged/replay.lsrk', 'oracle/page/table.lsrk', 'oracle/page/decode.lsrk',
                   *sorted(Path('.').glob('*/oracle/replay.lsrk'))])
    suite = work / 'replay.lsrk'
    suite.write_text(production + '\n' + replay + '\n' + '\n'.join(tests.values()))
    graph = work/'modules'
    report['replay_imports'] = replay_graph(graph, suite)
    suite = graph/suite.name
    phase = 'rung2'
    passed = json.loads(run(laser, 'test', suite, '--json'))
    assert passed['ok'] and passed['passed'] == len(tests)
    r2 = report['rung2'] = dict(vectors=counts, sha256=digest(raw), tests=passed['passed'],
                                arms=passed['arms'], rejected=[])
    print('Replay', counts, passed['arms'], flush=True)
    # Cargo keeps its two build jobs. The two independent mutation workers
    # take the remaining slots and write only their own K programs.
    with ThreadPoolExecutor(max_workers=1) as background:
        mutations = background.submit(portable_mutations, production, replay, tests, r2)
        phase = 'rung1'
        build(src)
        main = work/'native'/src.name
        report['rung1'] = dict(native64=verify(main, 'native64'), wasm32=verify(main, 'wasm32'))
        print('Lean', report['rung1'], flush=True)
        phase = 'wasm32'
        wasm = work / 'replay.wasm'
        run(laser, 'build', suite, '--target=wasm32', '--release', '--lean', '-o', wasm)
        report['wasm_tests'] = int(run('node', 'oracle/wasm.js', wasm))
        assert report['wasm_tests'] == len(tests)
        for phase in ('page', 'slots', 'holds', 'ties'):
            report[phase] = check_owner(phase, work, run, verify, digest)
            print(phase, report[phase], flush=True)
        phase = 'rung3'
        report['rung3'] = integrated(lane, work, run)
        mutations.result()
    print(report['rung3'])
    groups = [report[g] for g in ('page', 'slots', 'holds', 'ties')]
    report['totals'] = dict(portable_rows=sum(counts.values()),
                            three_arm_tests=len(tests) + sum(g['tests'] for g in groups),
                            bounded_three_arm_tests=sum(g['bounded']['tests'] for g in groups),
                            wasm_tests=report['wasm_tests'] + sum(g['wasm_tests'] + g['bounded']['wasm_tests'] for g in groups),
                            rejected=len(r2['rejected']) + sum(len(g['rejected']) for g in groups))
    active = os.environ.get('K_PIN') or os.environ['LASER_PIN']
    if 'KPORT' in os.environ:
        current = Path(os.environ['KPORT'])/'compiler-pin'
        if current.is_file():
            active = current.read_text().strip()
    if active != report['compiler_pin']:
        raise RuntimeError('Compiler changed during check to ' + active)
    phase = 'sections'
    fresh = work/'combined.json'
    fresh.write_text(json.dumps(dict(report, commands=steps)))
    for group, info in writers.items():
        if info['check'] != 'pending joined results':
            continue
        info['check'] = 'failed'
        print(run('./check.sh', '--joined', fresh, cwd=Path(group).resolve()).strip())
        info['check'] = 'passed'
    faults.record(work, report)
    from checkpoint import save
    save(lane, work, dict(report,commands=steps))
    print(report['totals'])


if __name__ == '__main__':
    assert sys.argv[1:] in ([], ['bench'])
    try:
        check(len(sys.argv) > 1)
    except Exception as err:
        report['failures'].append(str(err))
        raise
    finally:
        if len(sys.argv) == 1:
            report['commands'] = steps
            Path('evidence.json').write_text(json.dumps(report, indent=2)+'\n')

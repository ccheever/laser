"""Run from session_cases with build products isolated from the source tree."""
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parents[1]
ROOT = HERE.parent
sys.path[:0] = [str(ROOT / 'oracle'), str(ROOT)]
from identity import pins, save
import parity_report
import sweeps

PROGRAMS = {}
from session.oracle.inputs import dependencies

PROBE = sys.argv[2] if len(sys.argv) == 3 and sys.argv[1] in ("probe", "probe-wasm") else None
REPLAY = sys.argv[1:] == ["replay"] or PROBE is not None
RUST = None if REPLAY else Path(os.environ["RUST_TREE"]).resolve()
TARGET = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
LASER = os.environ["LASER"]
TARGET.mkdir(parents=True, exist_ok=True)
WORK = Path(tempfile.mkdtemp(dir=TARGET, prefix="session_cases_"))
os.environ["TMPDIR"] = str(WORK)
report = dict(**pins(RUST, LASER), rungs={"1": [], "2": [], "3": []})


def public(value):
    for path, var in [(WORK, "BUILD"), (LASER, "LASER"), (RUST, "RUST_TREE"),
                      (TARGET, "CARGO_TARGET_DIR"), (ROOT, "PLAN")]:
        if path is not None:
            value = value.replace(str(path), "$" + var)
    return value


def run(rung, *args, cwd=WORK, wrapper=None, seed=None, **extra):
    assert not wrapper
    cmd = list(map(str, args))
    result = subprocess.run(cmd, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    out = result.stdout
    entry = dict(command=public(shlex.join(cmd)), cwd=public(str(cwd)), exit=result.returncode, **extra)
    report["rungs"][str(rung)].append(entry)
    if cmd[:2] == [LASER, "test"]:
        passed, n = parity_report.counts(out, result.returncode, cwd, cmd[2])
        entry.update(passed=passed, tests=n, test_report_version=2)
        if seed and passed < n and result.returncode == 1:
            entry.update(seed=seed, mutation_refused=True)
            return out
    if seed == 'write_bypass' and result.returncode == 101 and 'length mismatch at ' in out:
        entry.update(mutation=seed, mutation_refused=True, diagnostic=public(out[-600:]))
        return out
    if result.returncode or seed:
        entry.update(output=public(out[-2000:]))
        raise RuntimeError(str(entry))
    proof = re.search(r"(\d+)/(\d+) (?:sites Lean-certified|CheckIr sites approved by Lean)|LEAN (\d+)/(\d+)", out)
    if proof:
        a, n = [int(x) for x in proof.groups() if x]
        entry.update(lean_approved=a, lean_residual=n-a)
    elif "--lean" in cmd and "--owner" not in cmd:
        raise ValueError(out[-600:])
    return out


def clock_vectors():
    src = (RUST / 'engine/core-plan/tests/state.rs').read_text()
    name = 'fn the_clock_limit_holds_with_and_without_state()'
    case = src[src.index(name):]
    contract, = re.findall(r'("component App(?:\\.|[^"\\])*")', case)
    (WORK / "state.contract").write_text(json.loads(contract))
    shutil.copyfile(RUST / 'apps/hello/app.contract', WORK / 'hello.contract')
    case = case.replace('../../../apps/hello/app.contract', 'hello.contract')
    case = case.replace('s.advance(', 'step(&mut s, ')
    marker = '        step(&mut s, 1.).unwrap();'
    assert case.count(marker) == 1
    case = case.replace(marker, '        println!("start\\t{}", s.now().to_bits());\n' + marker)
    (WORK / "clock_case.rs").write_text(case)
    shutil.copyfile(HERE / 'oracle/harvest.rs', WORK / 'harvest.rs')
    flags = dependencies(run, RUST, False)
    run(2, "rustc", "--edition=2024", *flags, WORK / "harvest.rs", "-o", WORK / "harvest", cwd=RUST)
    data = run(2, "./harvest")
    agree("clock.tsv", data)
    return data


def agree(name, data):
    path = HERE / "oracle" / name
    (WORK / name).write_text(data)
    if data != path.read_text():
        raise ValueError(f"Rust answers changed for {name}")
    report[name] = dict(lines=len(data.splitlines()), sha256=hashlib.sha256(data.encode()).hexdigest())


def clock_tests(data):
    body = [(HERE / "oracle/replay.lsrk").read_text()]
    count = 0
    for line in data.splitlines():
        op, *args = line.split('\t')
        if op == 'start':
            if count:
                body.append('\treturn true')
            count += 1
            body.extend([f'pub fn test_cp_session_cases_clock_{count}() -> bool:',
                         '\tfacets no_gc', '\tvar cell: FixedArray[u64,1]=fixed_new()', f'\tcell[0]={args[0]}'])
        else:
            assert op == 'advance'
            before, delta, status, after = args
            body.append(f'\tif not cp_session_cases_step(edit cell: cell.as_mut_slice(), before: {before}, '
                        f'delta: {delta}, status: {status}, after: {after}): return false')
    body.extend(['\treturn true', 'pub fn test_cp_session_cases_clock_mismatches() -> bool:',
                 '\tfacets no_gc', '\tvar cell: FixedArray[u64,1]=fixed_new()'])
    # A wrong prior value, refusal or next value must never match.
    first = data.splitlines()[1]
    _, before, delta, status, after = first.split('\t')
    for prior, result, final in [(after, status, after), (before, '4', after), (before, status, before)]:
        body.append(f'\tcell[0]={before}')
        body.append(f'\tif cp_session_cases_step(edit cell: cell.as_mut_slice(), before: {prior}, '
                    f'delta: {delta}, status: {result}, after: {final}): return false')
    return '\n'.join([*body, '\treturn true', ''])


def replay(stem, source, tests, mutations):
    if PROBE and PROBE != stem:
        return
    path = stem + '.lsrk'
    PROGRAMS[stem] = source + '\n' + tests
    (WORK / path).write_text(PROGRAMS[stem])
    if PROBE and sys.argv[1] == 'probe':
        run(2, *parity_report.command(LASER, path))
        return
    if PROBE:
        n = len(re.findall(r'^(?:pub )?fn test_\w+\(', source + '\n' + tests, re.M))
        assert n > 0
    else:
        run(1, LASER, 'verify', path, '--lean')
        run(2, *parity_report.command(LASER, path))
        n = report["rungs"]["2"][-1]["tests"]
    run(1, LASER, "build", path, "--release", "--lean", "--target=wasm32", "-o", stem + ".wasm")
    out = run(2, "node", ROOT / "oracle/wasm.js", stem + ".wasm", "--suite", path, n)
    checked, expected = map(int, re.fullmatch(r"wasm replay (\d+)/(\d+) passed", out.strip()).groups())
    assert checked == expected == n
    report['rungs']['2'][-1].update(passed=checked, tests=expected)
    if PROBE:
        return
    for name, old, new in mutations:
        if source.count(old) != 1:
            raise ValueError(old)
        changed = name + '.lsrk'
        (WORK / changed).write_text(source.replace(old, new) + '\n' + tests)
        run(2, *parity_report.command(LASER, changed), seed=name)
    print(f'{stem} passed {n} three-arm and wasm tests, rejected {len(mutations)} mutations', flush=True)


def clock(data):
    replay('clock', (ROOT / 'session/clock.lsrk').read_text(), clock_tests(data), [
        ('signed_zero', 'step<=0.0', 'step<0.0'),
        ('finite_mask', 'bits&0x7ff0000000000000', 'bits&0x7ff8000000000000'),
        ('limit', 'now>9007199254740991.0', 'now>=9007199254740991.0'),
        ('finite', 'return 3', 'return 4'),
        ('bypass', 'clock[0]=f64_to_bits(now)', 'clock[0]=clock[0]'),
        ('negative', 'step<=0.0', 'step< -1.0'),
    ])


def portable():
    import font
    import edges
    import bounds
    import route
    import suite
    import values
    read = lambda name: (HERE / 'oracle' / name).read_text()
    clock(read("clock.tsv"))
    replay('bounds', suite.subset(['cp_session_preflight', 'cp_session_launchable', 'cp_session_boot_error', 'cp_session_advance']),
           bounds.tests(read('bounds.tsv')), bounds.EDITS)
    replay('store', suite.subset(suite.SETTINGS), suite.setting_tests(read('settings.tsv')), suite.STORE_EDITS)
    replay('font', font.provider(), font.tests(read('font.tsv')), font.EDITS)
    replay('forged', route.provider(), route.tests(read('route.tsv')), route.EDITS)
    data = suite.expand(read('calls.tsv'))
    data.update(edges.rows(read('edges.tsv')))
    tests = suite.tests(data) + edges.invalid_parent() + values.tests(read('writes.tsv'))
    replay('turns', suite.provider(), tests, suite.TURN_EDITS)
    if not PROBE:
        values.build(run, WORK, LASER)
        sweeps.verify(report, PROGRAMS)


def finish(stock, integrated):
    import cases
    import suite
    tests = cases.inventory(RUST)
    raw = (integrated/'observed.txt').read_text()
    if raw != (integrated/'mounted.txt').read_text():
        raise RuntimeError('Different session answers')
    data = suite.decode(raw)
    agree('calls.tsv', suite.compact(data))
    report['calls.tsv'].update(cases=len(data), calls=sum(map(len, data.values())))
    forged = 'a_forged_route_keeps_neither_a_duplicate_identity_nor_an_unmatched_url'
    font = 'route_font_size_checks_closed_alternatives_for_named_text_styles'
    assert font in tests and report['font.tsv']['lines'] == 4
    unresolved = sorted(set(tests) - set(data) - {forged, font})
    report['rust_only'] = unresolved
    assert set(data) < set(tests) and forged in tests
    assert unresolved == ['state::work_tests::the_window_payload_keeps_the_region_and_prepared_sizes']
    cases.compare(report, tests, stock, integrated)
    print('Matched stock verdicts and census', report['integration'], flush=True)
    return 0


def main():
    import edges
    import bounds
    import cases
    import native
    import route
    import suite
    import values
    if not PROBE:
        sweeps.base(report)
    if REPLAY:
        portable()
        if PROBE:
            assert len(report['rungs']['2']) == 1
        else:
            native.build(WORK, run, LASER)
        return 0
    clock_vectors()
    agree('bounds.tsv', bounds.harvest(run, RUST, WORK, dependencies(run, RUST, False)))
    agree('settings.tsv', suite.settings(run, RUST, WORK, dependencies(run, RUST, False)))
    agree('edges.tsv', edges.harvest(run, RUST, WORK, dependencies(run, RUST, False)))
    agree('route.tsv', route.harvest(run, RUST, WORK, dependencies(run, RUST, False)))
    agree('font.tsv', route.font(run, RUST, WORK, dependencies(run, RUST, False)))
    portable()
    writes = values.harvest(run, WORK, RUST, dependencies(run, RUST, False))
    agree('writes.tsv', writes)
    outcomes = list(map(int, writes.splitlines()[-1].split('\t')[1:]))
    generated = sum(outcomes) - writes.count('length\t')
    assert len(outcomes) == 4 and all(outcomes) and generated >= 1_000_000
    report['writes.tsv'].update(generated=generated, statuses=outcomes)
    print('Matched', generated, 'generated writes plus length boundaries', flush=True)
    for package in cases.PACKAGES:
        cases.execute(WORK, RUST, 'stock', package, cases.package_args(package), report['rungs']['3'], public)
    native.build(WORK, run, LASER)
    cases.mounted(WORK, RUST, TARGET, report, public)
    return finish(WORK, WORK)


if __name__ == '__main__':
    try:
        status = main()
    except Exception as error:
        if PROBE:
            shutil.rmtree(WORK)
        else:
            print('Retained', WORK)
        report['failure'] = public(str(error))
        raise
    else:
        if status:
            print(report['failure'])
        shutil.rmtree(WORK)
    finally:
        if not PROBE:
            save('replay.json' if REPLAY else 'evidence.json', report)
    sys.exit(status)

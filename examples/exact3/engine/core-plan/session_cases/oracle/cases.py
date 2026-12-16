"""Run each assigned test against the reference and the mounted session."""
from collections import Counter, defaultdict
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess

import observe
import entries

HERE = Path(__file__).resolve().parents[1]
PLAN = Path("engine/core-plan")


def inventory(rust):
    with (HERE.parent / 'GROUPS.tsv').open() as f:
        row, = [r for r in csv.DictReader(f, delimiter='\t') if r["group"] == "session_cases"]
    paths = row['paths'].split(',')
    with (HERE / 'coverage.csv').open() as f:
        records = list(csv.DictReader(f))
    assert Counter(paths) == Counter(r['rust_path'] for r in records)
    result = {}
    for row in records:
        path = Path(row['rust_path'])
        content = (rust / path).read_text()
        assert int(row['rust_lines']) == content.count('\n') and row['kind'] == 'test'
        names = re.findall(r'^#\[test\]\n(?:#\[cfg\(target_pointer_width = "64"\)\]\n)?fn (\w+)\(', content, re.M)
        assert names and len(names) == content.count('#[test]'), path
        prefix = ''
        if 'src' in path.parts:
            module = 'work_tests' if path.stem == 'state_work_tests' else path.stem
            prefix = 'state::' + module + '::'
        for name in names:
            assert prefix + name not in result
            result[prefix + name] = path
    return result


def identical(rust, dest, paths):
    for path in set(paths):
        if (rust / path).read_bytes() != (dest / path).read_bytes():
            raise ValueError('Changed fixture ' + str(path))


def execute(work, dest, label, package, args, record, public, env=None):
    cmd = ['cargo', 'test', '--offline', '--locked', '--no-fail-fast', '-p', package, *args]
    print('Testing', label, package, flush=True)
    log = work / (label + '-' + package)
    run_env = dict(os.environ, EXACT_CORE_PLAN_CENSUS_OUTPUT=str(work / (label + '.tsv')))
    if env:
        run_env.update(env)
    with log.open('w') as out, log.with_suffix('.err').open('w') as stderr:
        res = subprocess.run(cmd, cwd=dest, env=run_env, stdout=out, stderr=stderr)
    stdout = log.read_text()
    err = log.with_suffix('.err').read_text()
    results = statuses(stdout)
    failed = [case for case, status in results if status == "FAILED"]
    counts = re.findall(r"^test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;", stdout, re.M)
    passed, failures, ignored = [sum(int(t[i]) for t in counts) for i in range(3)]
    info = dict(mode=label, command=public(shlex.join(cmd)), cwd=public(str(dest)), exit=res.returncode,
                passed=passed, failed=failures, ignored=ignored, failures=failed)
    if package == 'exact-core-cost':
        held = re.search(r'HELD first revision: one row (\d+) bytes, 10,000 rows (\d+), (\d+) a row', stdout)
        if held:
            info['first_revision_bytes'] = dict(zip(['one', 'ten_thousand', 'per_row'], map(int, held.groups())))
    record.append(info)
    census = work / (label + ".tsv")
    if census.is_file() and package == 'exact-core-plan':
        info['census_sha256'] = hashlib.sha256(census.read_bytes()).hexdigest()
    if res.returncode:
        info['diagnostic'] = public('\n'.join(line for line in (stdout + '\n' + err).splitlines()
                                        if re.search('panicked at|census differs|^error|^  (left|right):', line))[-2400:])
        print(info['diagnostic'], flush=True)
    print(label, passed, failures, ignored, flush=True)
    return info, results, err


def traces(work, dest, label, tests, record, public, env):
    args = ['--lib', '--test', 'state', '--test', 'events', '--test', 'routes', '--',
            '--test-threads=1', '--nocapture', '--exact', *tests]
    info, results, err = execute(work, dest, label, 'exact-core-plan', args, record, public, env)
    data = observations(err, tests)
    info['calls'] = dict(Counter(op for seq in data.values() for op, _ in seq))
    info['observed_cases'] = len(data)
    if info['exit'] or Counter(results) != Counter((name, 'ok') for name in tests):
        raise RuntimeError(label + ' incomplete: ' + str(set(tests) - {n for n, s in results if s == 'ok'}))
    return data


def observations(err, tests):
    data = defaultdict(list)
    for line in err.splitlines():
        if not line.startswith('CP_CASE\t'):
            continue
        _, name, op, row = line.split('\t')
        assert name in tests, name
        data[name].append((op, json.loads(row)))
    return data


def vector_text(tests, traces):
    rows = []
    for name in tests:
        seq = traces.get(name, [])
        for i, (op, values) in enumerate(seq):
            rows.append(f'{name}\t{i}\t{op}\t' + ','.join(map(str, values)))
    return '\n'.join(rows) + '\n'


def statuses(stdout):
    # With --nocapture the test's own stdout can precede the verdict.
    pattern = r"^test (\S+) \.\.\. (?:[^\n]*\n(?!test ))*?(ok|FAILED|ignored)\b"
    return re.findall(pattern, stdout, re.M)


def mounted(work, rust, target, report, public):
    """Use one private build directory. Rebuild the changed package for each mode."""
    import native
    import platform
    tests = inventory(rust)
    dest = native.copy_tree(rust, work)
    private = work / 'cargo'
    private.mkdir()
    # A copy-on-write clone can reuse already built third-party dependencies.
    if platform.system() == 'Darwin' and (target / 'debug').is_dir():
        clone = subprocess.run(['cp', '-cR', target/'debug', private/'debug'])
        if clone.returncode and (private/'debug').exists():
            shutil.rmtree(private/'debug')
    env = dict(CARGO_TARGET_DIR=str(private), CP_CASE_SKIP='', CP_CASE_CORRUPT='')
    abi = {n.upper()+'_ABI': str(work/(n+'_abi')) for n, _, _ in native.OWNERS}
    base = dest / PLAN
    data = {}
    for mode in ('observed', 'mounted', 'integrated'):
        if mode != 'observed':
            base.rename(work / ('prior_' + mode))
            shutil.copytree(rust / PLAN, base)
            native.adapt(dest)
            env.update(abi)
            if mode == 'mounted':
                import regions
                regions.install(dest)
                regions.configure(env, work/'regions_abi')
                entries.install(base, work)
        if mode != 'integrated':
            observe.install(base, mode == 'mounted')
        for file in ('build.rs', 'src/lib.rs', 'src/state.rs'):
            (base / file).touch()
        identical(rust, dest, tests.values())
        if mode != 'integrated':
            data[mode] = traces(work, dest, mode, tests, report['rungs']['2'], public, env)
            (work / (mode + '.txt')).write_text(vector_text(tests, data[mode]))
            if mode == 'mounted':
                entries.check(work, dest, data['observed'], tests, report, public, env, execute, observations)
            continue
        for package in PACKAGES:
            execute(work, dest, mode, package, package_args(package), report['rungs']['3'], public, env)
        # Exercise the lead's existing bypass seeds in the unchanged unit fixtures.
        for key, seed, test in [
            ('CP_BOOT_FAULT', 'launch', 'state::budget_tests::an_outgoing_window_is_spent_before_its_replacement_charges'),
            ('CP_SETTINGS_FAULT', 'save', 'state::settings_tests::root_settings_arrive_before_initializers_and_follow_accepted_changes'),
            ('CP_IMAGE_FAULT', 'skip', 'state::work_tests::a_guard_switch_moves_the_read_set_and_its_subscription'),
        ]:
            info, results, _ = execute(work, dest, seed, 'exact-core-plan', ['--lib', '--', '--exact', test],
                                       report['rungs']['2'], public, {**env, key: seed})
            info.update(mutation=f'{key}={seed}', mutation_refused=results == [(test, 'FAILED')] and info['exit'] == 101)
            if not info['mutation_refused']:
                raise RuntimeError('bypass survived ' + key)
    if data['observed'] != data['mounted']:
        diff = [n for n in tests if data['observed'].get(n) != data['mounted'].get(n)]
        raise RuntimeError(f'different decisions in {diff}')
    return data['observed']


PACKAGES = ['exact-core-plan', 'exact-core-cost']


def package_args(package):
    # The cost harness uses a process-wide live-byte counter. Run the same
    # tests serially on both sides so concurrent libtest workers do not move it.
    if package == 'exact-core-cost':
        return ['--', '--test-threads=1', '--show-output']
    return ['--', '--test-threads=2']


def compare(report, tests, stock, integrated):
    """Match every verdict, including ignored tests and out-of-group failures."""
    for seed, diagnostic in [('launch', 'skipped launch'), ('save', 'left: []'), ('skip', 'left: [0]')]:
        entry, = [e for e in report['rungs']['2'] if e.get('mode') == seed]
        output = (integrated / (seed + '-exact-core-plan')).read_text()
        if not entry['mutation_refused'] or diagnostic not in output:
            raise RuntimeError(f'Unexpected outcome for {seed}: {output[-500:]}')
        entry['confirmed'] = diagnostic
    records = report['rungs']['3']
    checks = report['integration'] = {}
    for package in PACKAGES:
        def results(work, mode):
            item, = [entry for entry in records
                     if entry['mode'] == mode and f'-p {package} ' in entry['command']]
            log = (work / f'{mode}-{package}').read_text()
            verdicts = Counter(statuses(log))
            assert sum(verdicts.values()) == item['passed'] + item['ignored'] + item['failed']
            assert item['passed'] and len(item['failures']) == item['failed']
            if item['exit'] != (101 if item['failed'] else 0):
                raise RuntimeError(f'Abnormal {mode} package exit: {item}')
            if item['failed'] and (package != 'exact-core-plan' or
                                     item['failures'] != ['app_and_declared_fixture_plans'] or
                                     'census differs at line 1;' not in item.get('diagnostic', '')):
                raise RuntimeError(f'Unexpected {mode} failures: {item}')
            if package == 'exact-core-cost' and 'first_revision_bytes' not in item:
                raise RuntimeError(f'Missing first revision heap reading in {mode}')
            return verdicts

        reference = results(stock, 'stock')
        actual = results(integrated, 'integrated')
        checks[package] = dict(matching=reference == actual, tests=sum(actual.values()))
        if reference != actual:
            raise RuntimeError(f'{package} changed results: {reference-actual}, {actual-reference}')
        if package == 'exact-core-plan':
            missing = Counter((name, 'ok') for name in tests) - actual
            if missing:
                raise RuntimeError(f'Assigned tests missing or failing: {missing}')
            checks['assigned_passed'] = len(tests)
            checks['identical_census'] = (stock/'stock.tsv').read_bytes() == (integrated/'integrated.tsv').read_bytes()
            if not checks['identical_census']:
                raise RuntimeError('The mounted census changed')
    checks['stock_failures'] = [name for item in records if item['mode'] == 'stock'
                                for name in item['failures']]
    checks['rung_3_passed'] = not any(entry['exit'] for entry in records)

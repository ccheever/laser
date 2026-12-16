"""Full, unfiltered suites plus a second configuration and negative controls."""
from collections import Counter, defaultdict
import os
import re
from corpus import events, expected, inventory, digest, FILTERS, EXTRA
import adapter


def diagnostic(output):
    lines = []
    for line in output.splitlines():
        if ('panicked at' in line or line.startswith(('assertion ', 'census differs', 'error[',
                '  left:', ' right:', 'error: could not compile'))):
            lines.append(re.sub(r' \(\d+\) panicked', ' panicked', line[:400]))
    return lines[:30]


def observations(output, config, cases, row):
    actual = events(output)
    calls = defaultdict(set)
    for name, kind in re.findall(r'CALL (\S+) (launch|window|inspect)$', output, re.M):
        calls[name].add(kind)
    problems = []
    matched = 0
    for name, inputs in cases[config].items():
        if name == EXTRA:
            continue
        required = set()
        if name.startswith('eager_lists::'):
            required.add('inspect')
        else:
            required.add('launch')
            if inputs['windows']:
                required.add('window')
        missing = required - calls[name]
        if missing:
            problems.append(dict(test=name, missing=sorted(missing)))
        want = inputs['events']
        got = actual.get(name, [])
        if want != got:
            first = next((i for i, (x, y) in enumerate(zip(want, got)) if x != y), min(len(want), len(got)))
            problems.append(dict(test=name, first_event=first,
                                 expected=want[first:first+1], received=got[first:first+1]))
        else:
            matched += len(got)
    row.update(events_matched=matched, different=problems, configuration=config,
               exercised=Counter(kind for seen in calls.values() for kind in seen))
    return not problems


def suite(work, cwd, run, cargo, env, mode, records):
    census = work / (mode+'.tsv')
    census.unlink(missing_ok=True)
    env = dict(env, EXACT_CORE_PLAN_CENSUS_OUTPUT=str(census))
    out = run(3, *cargo, '-p', 'exact-core-cost', '--', '--test-threads=1', '--show-output',
              cwd=cwd, env=env, log=mode+'.log', expect=None, mode=mode)
    row = records[-1]
    row.update(diagnostics=diagnostic(out))
    if census.is_file():
        row.update(census_sha256=digest(census.read_bytes()), first_line=census.read_text().splitlines()[0])
    packages = defaultdict(Counter)
    tests = Counter()
    package = None
    for line in out.splitlines():
        if line.strip().startswith(('Running ', 'Doc-tests ')):
            package = 'cost' if re.search('core[-_]cost', line) else 'plan'
        m = re.match(r'^test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;', line)
        if m:
            packages[package].update(dict(zip(('passed','failed','ignored'), map(int, m.groups()))))
        m = re.match(r'^test (\S+) \.\.\.', line)
        if m:
            tests[package, m[1]] += 1
    row.update(packages=packages)
    failures = re.findall(r"^thread '([^']+)' .*?panicked at", out, re.M)
    row.update(failures=[f for f in failures if f != '<unnamed>'])
    print(mode, dict(packages), row['failures'], flush=True)
    return out, tests


def controls(run, dest, env, cargo, records):
    entries = [
        ('inspect', '--test', 'hello', 'eager_lists::eager_percentage_height_needs_an_exact_block_basis'),
        ('window', '--lib', None, FILTERS[0] + 'replacing_every_list_key_clamps_the_previous_reading_offset'),
        ('launch', '--lib', None, FILTERS[1] + 'streaming_tests::same_height_on_a_new_branch_subscribes_to_its_inputs'),
    ]
    for entry, scope, binary, case in entries:
        selector = [scope] + ([binary] if binary else [])
        out = run(2, *cargo, *selector, '--', '--exact', case, '--nocapture',
                  cwd=dest, env=dict(env, CP_WINDOW_SKIP=entry),
                  log='skip-'+entry+'.log', expect=101, bypass=entry)
        assert f'BYPASS {entry}' in out and records[-1]['failed'] == 1, entry
        assert 'test result: FAILED. 0 passed; 1 failed' in out, entry


def check(work, rust, target, run, cargo, cases, rungs, appkit):
    dest = adapter.install_adapter(work, rust, target)
    env = adapter.environment(work)
    inventory(rust, dest)
    stock, names = suite(work, rust, run, cargo, os.environ, 'stock', rungs['3'])
    adapted, actual = suite(work, dest, run, cargo, env, 'adapted', rungs['3'])
    stock_step, step = rungs['3'][-2:]
    same = (names == actual and bool(names) and step['failures'] == stock_step['failures']
            and step['packages'] == stock_step['packages'])
    same_census = ('census_sha256' in step and step['census_sha256'] == stock_step.get('census_sha256'))
    step.update(same_outcomes=same, same_census=same_census)
    matched = observations(adapted, 'default', cases, step)
    controls(run, dest, env, cargo, rungs['2'])
    host = dict(env, RUSTC_WORKSPACE_WRAPPER=str(appkit), CP_INNER_WRAPPER=env['RUSTC_WORKSPACE_WRAPPER'])
    output = run(3, *cargo, '--lib', '--', '--test-threads=1', '--show-output', FILTERS[0],
                 cwd=dest, env=host, expect=None, log='adapted-appkit.log')
    extra = rungs['3'][-1]
    extra.update(diagnostics=diagnostic(output))
    matched &= observations(output, 'appkit', cases, extra)
    return (matched and same and same_census and not any(r['exit'] for r in rungs['3'])
            and extra['passed'] == 27 and 'cost' in step['packages'])

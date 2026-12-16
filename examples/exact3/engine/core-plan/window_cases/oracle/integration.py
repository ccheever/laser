"""Full, unfiltered suites plus a second configuration and negative controls."""
from collections import Counter, defaultdict
import os
import re
from corpus import events, digest, FILTERS, EXTRA


CHARGE = FILTERS[1] + 'row_charge_rejects_overflow_and_keeps_the_exact_limit'
REPLACE = FILTERS[0] + 'replacing_every_list_key_clamps_the_previous_reading_offset'
PAGE = FILTERS[1] + 'page_tests::appending_a_page_keys_only_its_items_and_keeps_the_mounted_window'
TURN = FILTERS[1] + 'ordered_turns_tests::earlier_ports_are_ordered_once_and_consumed_once'
BRANCH = FILTERS[1] + 'streaming_tests::same_height_on_a_new_branch_subscribes_to_its_inputs'
EXPECTED = '1043e56659cef21294f7c11ae56b9cbbc762203610360462061e17bd98506615'
ACTUAL = '7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904'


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
    for name, kind in re.findall(r'CALL (\S+) (launch|window|inspect|lead|charge|feedback|append|delivery|turn|invalidate)$', output, re.M):
        calls[name].add(kind)
    problems = []
    matched = 0
    for name, inputs in cases[config].items():
        if name == EXTRA:
            continue
        required = set()
        if inputs['plans'] or name.startswith('eager_lists::'):
            required.add('inspect')
        if not name.startswith('eager_lists::') or name.endswith((
                '_cannot_read_a_component_carrier_as_a_match', '_reads_only_the_enclosing_item')):
            required.add('launch')
        if inputs['windows']:
            required.add('window')
        if name == CHARGE:
            required.add('charge')
        if name == REPLACE:
            required.update(('lead', 'feedback'))
        if any(event.startswith('delivery ') for event in inputs['events']):
            required.add('delivery')
        if name == PAGE:
            required.add('append')
        if name == TURN:
            required.add('turn')
        if name.startswith(FILTERS[1] + 'streaming_tests::'):
            required.add('invalidate')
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


def suite_result(out, row, census):
    row.update(diagnostics=diagnostic(out),
               failed_targets=re.findall(r'^error: (\d+) target[s]? failed:', out, re.M))
    if census:
        census, row['ledger_sha256'] = census
    if census and census.is_file():
        row.update(census_sha256=digest(census.read_bytes()), first_line=census.read_text().splitlines()[0])
    packages = defaultdict(Counter)
    tests = Counter()
    package = None
    # The observer writes directly to stderr between the running test's
    # name and its result. Only strip those lines for the harness parser.
    text = re.sub(r'\nEVENT [^\n]*\n', '', out)
    for line in text.splitlines():
        if line.strip().startswith(('Running ', 'Doc-tests ')):
            package = 'cost' if re.search('core[-_]cost', line) else 'plan'
            binary = line.split(' (')[0].strip()
        m = re.match(r'^test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;', line)
        if m:
            packages[package].update(dict(zip(('passed', 'failed', 'ignored'), map(int, m.groups()))))
        m = re.match(r'^test (\S+) \.\.\. (ok|FAILED|ignored)\b', line)
        if m:
            tests[package, binary, m[1], m[2]] += 1
    row.update(packages=packages, tests_identified=sum(tests.values()),
               failures=[name for _, _, name, result in tests if result == 'FAILED'])
    print(dict(packages), row['failures'], flush=True)
    return tests


def compare(cases, records, stock, adapted):
    assert len(records) == len(stock) + 1 == 3
    names, others, actual = [
        suite_result(out, row, census) for row, (out, census) in zip(records, [*stock, adapted])]
    plan, cost, step = records
    same = (names + others == actual and bool(names) and bool(others)
            and step['packages'] == {**plan['packages'], **cost['packages']}
            and all(row['tests_identified'] == row['passed'] + row['failed'] + row['ignored']
                    for row in records))
    same_census = ('census_sha256' in step and step['census_sha256'] == plan.get('census_sha256'))
    step.update(same_outcomes=same, same_census=same_census)
    return observations(adapted[0], 'default', cases, step) and same and same_census


def suite(work, cwd, run, cargo, env, mode):
    census = None
    if mode != 'stock-cost':
        census = work / ('stock.tsv' if mode == 'stock-plan' else 'adapted.tsv')
        census.unlink(missing_ok=True)
        env = dict(env, EXACT_CORE_PLAN_CENSUS_OUTPUT=str(census))
    out = run(3, *cargo, '--', '--test-threads=1', '--show-output',
              cwd=cwd, env=env, log=mode+'.log', expect=None, mode=mode)
    if census:
        ledger = cwd / 'engine/core-plan/tests/census.tsv'
        # Record both sides so a changed stock baseline cannot silently
        # acquire the exception for this specific pin.
        return out, (census, digest(ledger.read_bytes()))
    return out, None


def controls(run, dest, env, cargo, records):
    entries = [
        ('inspect', '--test', 'hello', 'eager_lists::eager_percentage_height_needs_an_exact_block_basis'),
        ('window', '--lib', None, REPLACE),
        ('delivery', '--lib', None, PAGE),
        ('append', '--lib', None, PAGE),
        ('charge', '--lib', None, CHARGE),
        ('lead', '--lib', None, REPLACE),
        ('feedback', '--lib', None, REPLACE),
        ('launch', '--lib', None, BRANCH),
        ('invalidate', '--lib', None, BRANCH),
        ('turn', '--lib', None, TURN),
    ]
    for entry, scope, binary, case in entries:
        selector = [scope] + ([binary] if binary else [])
        out = run(2, *cargo, *selector, '--', '--exact', case, '--nocapture',
                  cwd=dest, env=dict(env, CP_WINDOW_SKIP=entry),
                  log='skip-'+entry+'.log', expect=101, bypass=entry)
        assert f'BYPASS {entry}' in out and records[-1]['failed'] == 1, entry
        assert 'test result: FAILED. 0 passed; 1 failed' in out, entry
        records[-1].update(mutation_refused=True, diagnostics=diagnostic(out))


def suites(work, rust, dest, env, run, cargo):
    stock_env = dict(os.environ, CARGO_PROFILE_TEST_DEBUG='0',
                     CARGO_TARGET_DIR=str(work / 'stock-target'))
    stock = [suite(work, rust, run, [*cargo[:-1], 'exact-core-' + pkg], stock_env, 'stock-' + pkg)
             for pkg in ['plan', 'cost']]
    adapted = suite(work, dest, run, [*cargo, '-p', 'exact-core-cost'], env, 'adapted')
    return stock, adapted


def check(work, dest, env, run, cargo, cases, rungs, appkit, stock, adapted):
    matched = compare(cases, rungs['3'], stock, adapted)
    controls(run, dest, env, cargo, rungs['2'])
    host = dict(env, RUSTC_WORKSPACE_WRAPPER=str(appkit), CP_INNER_WRAPPER=env['RUSTC_WORKSPACE_WRAPPER'])
    output = run(3, *cargo, '--lib', '--', '--test-threads=1', '--show-output', FILTERS[0],
                 cwd=dest, env=host, expect=None, log='adapted-appkit.log')
    extra = rungs['3'][-1]
    extra.update(diagnostics=diagnostic(output))
    matched &= observations(output, 'appkit', cases, extra)
    expected = len(set(cases['appkit']) - {EXTRA})
    matched &= extra['passed'] == expected and not extra['ignored']
    return classify(rungs['3'], matched)


def classify(records, matched):
    plan, cost, adapted, extra = records
    if not matched or cost['exit'] or cost['failed'] or extra['exit'] or extra['failed']:
        return 'regression'
    if all(not r['exit'] and not r['failed'] for r in records):
        return 'pass'
    for row in (plan, adapted):
        if not (row['exit'] == 101 and row['failed'] == 1
                and row['failed_targets'] == ['1']
                and row['failures'] == ['app_and_declared_fixture_plans']
                and row.get('ledger_sha256') == EXPECTED
                and row.get('census_sha256') == ACTUAL and row.get('first_line') == 'apps\t83'
                and any(d.startswith('census differs at line 1;') for d in row['diagnostics'])):
            return 'regression'
    if plan['diagnostics'] != adapted['diagnostics']:
        return 'regression'
    return 'matched_pinned_census'

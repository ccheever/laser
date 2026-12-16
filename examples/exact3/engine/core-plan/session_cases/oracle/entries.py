"""Require completed K calls even when a shortcut could return the same answer."""
from collections import Counter
import re

import observe

# Only the calls projected by session_cases. The lead owns the rest of the ABI.
SCALARS = ['invoke', 'region', 'render', 'prepare', 'effects', 'spend', 'candidate', 'parent']
MESSAGES = {0: 'mount', 2: 'advance', 16: 'sample', 17: 'accept',
            123: 'bind', 124: 'setting', 125: 'answer'}
ENTRY = {'action': 'invoke', 'write': 'candidate'}
HELPERS = r'''
fn trace(entry: &str, skipped: bool) {
    if let Some(name) = std::thread::current().name() {
        let marker = if skipped { "CP_SKIP" } else { "CP_ENTRY" };
        std::eprintln!("\n{marker}\t{name}\t{entry}");
    }
}
fn corrupt(entry: &str) -> bool {
    static CHOICE: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    CHOICE.get_or_init(|| std::env::var("CP_CASE_CORRUPT").ok()).as_deref() == Some(entry)
}
fn bypass(entry: &str) -> bool {
    static CHOICE: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    let skip = CHOICE.get_or_init(|| std::env::var("CP_CASE_SKIP").ok()).as_deref() == Some(entry);
    if skip { trace(entry, true); }
    skip
}
'''


def install(base, work):
    # Make a probed copy of the generated bindings for the observed run only.
    # Keep the clean adapter and its generated bindings intact for integration.
    port = base/'src/state/port.rs'
    text = (work/'session_abi/session.rs').read_text()
    for name in SCALARS:
        start = text.index(f'pub fn cp_session_{name}(')
        end = text.index('\n}', start)
        body = text[start:end]
        assert body.count(f'unsafe {{ cps_cp_session_{name}(') == body.count('Ok(out_ret)') == 1
        body = body.replace('let st = unsafe', f'if super::bypass("{name}") {{ return Ok(Default::default()); }}\n    let st = unsafe')
        wrong = {'effects': '!out_ret', 'invoke': '11'}.get(name, 'out_ret ^ 1')
        body = body.replace('Ok(out_ret)', f'''super::trace("{name}", false);
    if super::corrupt("{name}") {{ return Ok({wrong}); }}
    Ok(out_ret)''')
        text = text[:start] + body + text[end:]
    select = ', '.join(f'{op} => "{name}"' for op, name in MESSAGES.items())
    send = 'let pair = unsafe { method0('
    assert text.count(send) == text.count('Ok(pair as u32)') == 1
    text = text.replace(send, 'let entry = match arg_op { ' + select + ', _ => "" };\n'
                        '        if !entry.is_empty() && super::bypass(entry) { return Ok(8); }\n        ' + send)
    text = text.replace('Ok(pair as u32)', 'if !entry.is_empty() { super::trace(entry, false); if super::corrupt(entry) { return Ok(8); } }\n        Ok(pair as u32)')
    port.with_name('probed.rs').write_text(text + HELPERS)
    observe.change(port, 'include!(concat!(env!("OUT_DIR"), "/session.rs"));', 'include!("probed.rs");')


def counts(err, prefix='CP_ENTRY'):
    return Counter((name, key) for name, key in re.findall('^' + prefix + r'\t([^\t\n]+)\t(\w+)$', err, re.M))


def required(data):
    expected = Counter()
    for case, rows in data.items():
        for op, _ in rows:
            expected[case, ENTRY.get(op, op)] += 1
            if op == 'sample':
                expected[case, 'accept'] += 1
        if case.startswith('state::settings_tests::'):
            for op in ['bind', 'setting', 'answer']:
                expected[case, op] += 1
        if case == 'the_clock_limit_holds_with_and_without_state':
            expected[case, 'advance'] += 1
    assert {op for _, op in expected} == set(SCALARS) | set(MESSAGES.values())
    return expected


def check(work, dest, data, tests, report, public, env, execute, observations):
    actual = counts((work/'mounted-exact-core-plan.err').read_text())
    minimum = required(data)
    if minimum - actual:
        raise RuntimeError(f'Missing runtime K calls: {minimum-actual}')
    steps = report['rungs']['2']
    summary = report['runtime_entries'] = {}
    for entry in sorted({key for _, key in minimum}):
        choices = [name for name, key in minimum if key == entry]
        # Prefer small cases with an independently observed branch decision.
        case = min(choices, key=lambda n: (len(data[n]), n))
        path = tests[case]
        target = ['--lib'] if 'src' in path.parts else ['--test', path.stem]
        args = [*target, '--', '--test-threads=1', '--nocapture', '--exact', case]
        item, results, err = execute(work, dest, 'omit_' + entry, 'exact-core-plan', args,
                                     steps, public, {**env, 'CP_CASE_SKIP': entry})
        removed = counts(err, 'CP_SKIP')[case, entry]
        # The same count comparison must reject the omitted call even if
        # libtest happens to accept its default return value.
        missed = (minimum - counts(err))[case, entry]
        killed = bool(removed and missed and (results, item['exit']) in
                      [([(case, 'ok')], 0), ([(case, 'FAILED')], 101)])
        item.update(mutation='CP_CASE_SKIP=' + entry, mutation_refused=killed,
                    skipped_calls=removed, missing_calls=missed)
        if not killed:
            raise RuntimeError(f'Unverified bypass of {entry}: {err[-400:]}')
        # After a real native return, alter just the returned decision. If
        # the adapter substitutes a Rust recomputation, neither the caller's
        # trace nor its original assertion will detect this change.
        item, results, err = execute(work, dest, 'alter_' + entry, 'exact-core-plan', args,
                                     steps, public, {**env, 'CP_CASE_CORRUPT': entry})
        completed = counts(err)[case, entry]
        changed = observations(err, tests).get(case, []) != data[case]
        failed = results == [(case, 'FAILED')] and item['exit'] == 101
        refused = bool(completed and (failed or (changed and results == [(case, 'ok')] and not item['exit'])))
        item.update(mutation='CP_CASE_CORRUPT=' + entry, mutation_refused=refused,
                    completed_calls=completed, trace_changed=changed)
        if not refused:
            raise RuntimeError(f'Unused K result at {entry} in {case}: {err[-400:]}')
        summary[entry] = dict(cases=len(choices), minimum=sum(minimum[n, entry] for n in choices),
                              completed=sum(actual[n, entry] for n in choices))

"""Thirty fixed edit/session histories, fresh facts, and detectable controls."""
# @ref LLP 0001.016#7-consolidated-experiments-and-acceptance — edited facts, stale mutations, and non-retaining copies.
import gc
import weakref

from semantic import FIELDS, Session, analyze, copied, revision


class Target:
    def __init__(self, index):
        self.values = {'index': index, 'items': [index, False, None]}


def sequence(index, policy='safe'):
    source = f'def item_{index}(value):\n    return value + {index}\n'
    edited = f'def item_{index}(value, extra=1):\n    return value + extra + {index + 1}\n'
    incomplete = f'def item_{index}(value,\n'
    session = Session(source, policy)
    violations, history = [], []
    def query(label, fields=FIELDS):
        got = session.query(fields)
        expected = {**analyze(session.source, fields), 'execution': session.execution}
        history.append({'action': label, 'source': session.source, 'fields': list(fields), 'result': got})
        if got != expected:
            violations.append({'code': 'fresh_mismatch', 'action': label, 'expected': expected, 'got': got})
        return got
    initial = query('initial')
    session.edit(edited); query('body_and_signature_edit')
    stale_revision = session.mutate(initial['revision'], initial['execution'], source)
    if stale_revision['accepted'] or session.source != edited:
        violations.append({'code': 'stale_revision_mutation', 'result': stale_revision})
    session.edit(incomplete)
    unknown = query('incomplete')
    if unknown.get('signatures') != {'status': 'unknown', 'reason': 'syntax_error'}:
        violations.append({'code': 'unknown_omitted', 'result': unknown})
    subset = query('omitted_unrequested_field', ('identities',))
    if 'signatures' in subset:
        violations.append({'code': 'omission', 'result': subset})
    session.edit(edited); query('syntax_repaired')
    for action in ('reset', 'reload'):
        old_execution = session.execution
        old_revision = revision(session.source)
        getattr(session, action)()
        outcome = session.mutate(old_revision, old_execution, source)
        history.append({'action': action, 'old_execution': old_execution, 'new_execution': session.execution, 'mutation': outcome})
        if outcome['accepted'] or session.source != edited:
            violations.append({'code': 'stale_execution_mutation', 'action': action, 'result': outcome})
    current = session.query()
    accepted = session.mutate(current['revision'], current['execution'], source)
    if not accepted['accepted'] or session.source != source:
        violations.append({'code': 'valid_mutation_no_progress', 'result': accepted})
    query('after_valid_mutation')
    target = Target(index)
    weak = weakref.ref(target)
    snapshot = session.inspect(target)
    target.values['items'].append('later')
    if snapshot['snapshot']['items'] != [index, False, None]:
        violations.append({'code': 'snapshot_alias', 'snapshot': snapshot})
    del target
    gc.collect()
    retained = weak() is not None
    if retained:
        violations.append({'code': 'snapshot_retention', 'alive_after_drop': retained})
    history.append({'action': 'copied_inspection', 'snapshot': snapshot, 'target_alive_after_drop': retained})
    return {'index': index, 'policy': policy, 'history': history, 'violations': violations, 'passed': not violations}


def run_queries():
    cases = [sequence(index) for index in range(30)]
    controls = []
    for policy, code in (('stale_cache', 'fresh_mismatch'), ('omit_unknown', 'unknown_omitted'),
                         ('ignore_execution', 'stale_execution_mutation'), ('retain_target', 'snapshot_retention')):
        case = sequence(0, policy)
        case['expected_violation'] = code
        case['passed'] = any(row['code'] == code for row in case['violations'])
        controls.append(case)
    class Custom:
        def __str__(self):
            raise AssertionError('custom formatting must not run')
    projection_tests = {
        'string_overflow_explicit': lambda: copied('x' * 1025).get('omitted_characters') == 1,
        'bytes_overflow_explicit': lambda: copied(b'x' * 1025).get('omitted_bytes') == 1,
        'list_overflow_explicit': lambda: copied(list(range(65))).get('omitted_items') == 1,
        'dict_overflow_explicit': lambda: copied({str(i): i for i in range(65)}).get('omitted_items') == 1,
        'depth_unknown_explicit': lambda: copied([1], depth=0)[0].get('reason') == 'depth_limit',
        'custom_value_unknown': lambda: copied(Custom()) == {'status': 'unknown', 'reason': 'unsupported_value'},
        'custom_key_unknown_without_formatting': lambda: copied({Custom(): 1}).get('reason') == 'unsupported_or_overlong_key',
    }
    projection_checks, projection_errors = {}, {}
    for name, test in projection_tests.items():
        try:
            projection_checks[name] = bool(test())
        except Exception as error:
            projection_checks[name] = False
            projection_errors[name] = str(error)
    return {'sequences': cases, 'controls': controls, 'projection_checks': projection_checks, 'projection_errors': projection_errors,
            'passed': all(case['passed'] for case in cases + controls) and all(projection_checks.values())}

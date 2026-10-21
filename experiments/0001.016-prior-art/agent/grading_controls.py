"""Post-trial grader audit controls, independent of saved subject submissions."""
# @ref LLP 0001.016#7-consolidated-experiments-and-acceptance — grade the declared behavior without a token representation assumption.
from grader import grade
from references import REPAIRS


OPAQUE_LEASE = '''class Lease:
    def __init__(self):
        self.closed = False
        self.pending = None
        self.deliveries = []

    def submit(self, payload):
        if self.closed or self.pending is not None:
            raise ValueError("unavailable")
        token = object()
        self.pending = [token, payload, False]
        return token

    def close(self):
        self.closed = True

    def complete(self, token):
        operation = self.pending
        if operation is None or token is not operation[0] or operation[2]:
            return False
        operation[2] = True
        if not self.closed:
            self.deliveries.append(operation[1])
        return True

    def retire(self, token):
        operation = self.pending
        if operation is None or token is not operation[0] or not operation[2]:
            return False
        self.pending = None
        return True

    def retained_bytes(self):
        return len(self.pending[1]) if self.pending is not None else 0
'''


def run_token_controls():
    integer = REPAIRS['resource_close']
    sources = (
        ('correct_integer_tokens', integer, True),
        ('correct_opaque_object_tokens', OPAQUE_LEASE, True),
        ('accept_any_token', integer.replace('token != self.token or ', ''), False),
        ('accept_any_integer', integer.replace('token != self.token', 'not isinstance(token, int)'), False),
        ('early_retirement', integer.replace(' or not self.done', ''), False),
        ('constant_token_reuse', integer.replace('self.token += 1', 'self.token = 1'), False),
    )
    cases = []
    for name, source, expected in sources:
        grading = grade('resource_close', source)
        cases.append({'name': name, 'expected_grade_passed': expected, 'grading': grading,
                      'passed': grading['passed'] == expected})
    return {'cases': cases, 'passed': all(case['passed'] for case in cases),
            'scope': 'post-hoc grader validation only; no model repairs or original trial records changed'}


def run_contract_controls():
    overwrite = REPAIRS['resource_close'] + '''
BaseLease = Lease
class Lease(BaseLease):
    def submit(self, payload):
        if self.payload is not None and not self.closed:
            self.payload = payload
            raise ValueError("occupied")
        return super().submit(payload)
'''
    reset = REPAIRS['callback_reset']
    append_on_replace = reset.replace('self.handlers[key] = callback',
                                      'self.handlers.pop(key, None)\n        self.handlers[key] = callback')
    specifications = (
        ('correct_reset_replacement_order', 'callback_reset', reset, None),
        ('overlapping_submit_overwrites_before_refusal', 'resource_close', overwrite,
         'overlapping_submit_preserves_original_operation'),
        ('same_key_replace_appends_to_end', 'callback_reset', append_on_replace,
         'same_key_replacement_preserves_insertion_order'),
    )
    cases = []
    for name, task, source, rejected_check in specifications:
        grading = grade(task, source)
        failures = [check['check'] for check in grading['checks'] if not check['passed']]
        passed = grading['passed'] if rejected_check is None else failures == [rejected_check]
        cases.append({'name': name, 'task': task, 'expected_rejected_check': rejected_check,
                      'grading': grading, 'passed': passed})
    return {'cases': cases, 'passed': all(case['passed'] for case in cases),
            'scope': 'only published overlapping-submit preservation and same-key insertion-order clauses'}

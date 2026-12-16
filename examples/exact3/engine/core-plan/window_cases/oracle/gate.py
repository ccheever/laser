"""Small regression controls for the known census exception."""
from integration import ACTUAL, EXPECTED, classify


def check():
    clean = dict(exit=0, failed=0)
    pinned = dict(exit=101, failed=1, failures=['app_and_declared_fixture_plans'],
                  ledger_sha256=EXPECTED, census_sha256=ACTUAL, first_line='apps\t83',
                  diagnostics=['census differs at line 1; inspect'], failed_targets=['1'])
    assert classify([clean] * 4, True) == 'pass'
    rows = [pinned, clean, pinned, clean]
    assert classify(rows, True) == 'matched_pinned_census'
    assert classify(rows, False) == 'regression'
    controls = 3
    for i in [0, 2]:
        for change in [dict(exit=0), dict(failed=2), dict(failures=['different']),
                       dict(ledger_sha256=''), dict(census_sha256=''), dict(first_line='apps\t82'),
                       dict(diagnostics=[]), dict(failed_targets=['2'])]:
            altered = rows.copy()
            altered[i] = dict(pinned, **change)
            assert classify(altered, True) == 'regression'
            controls += 1
    for i in [1, 3]:
        altered = rows.copy()
        altered[i] = dict(exit=101, failed=1)
        assert classify(altered, True) == 'regression'
        controls += 1
    return controls

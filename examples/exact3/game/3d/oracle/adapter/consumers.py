"""Require published callers to reach K, independently of the direct ABI probes."""
import csv
import hashlib
from pathlib import Path
import re


def require_calls(expected, actual):
    missing = expected - actual
    if missing:
        raise AssertionError(f'missing successful K calls: {sorted(missing)}')


def audit(work):
    manifest = Path(__file__).with_name('consumers.tsv')
    with manifest.open() as stream:
        rows = list(csv.DictReader(stream, delimiter='\t'))
    required = {(r['binding'], r['trace'], r['case']) for r in rows}
    names = {name for name, _, _ in required}
    assert len(names) == len(rows) > 0, 'one named consumer per observed binding'
    wrappers = set(re.findall(r'(?m)^pub fn (g3_\w+)\(', (work/'abi/g3.rs').read_text()))
    assert names <= wrappers, names - wrappers

    actual = set()
    for trace in sorted({trace for _, trace, _ in required}):
        assert Path(trace).name == trace and trace.endswith('.tsv')
        for line in (work/trace).read_text().splitlines():
            case, name = line.split('\t')
            assert name in wrappers, name
            actual.add((name, trace, case))
    require_calls(required, actual)
    # A call on another test thread cannot mask a skipped client. Remove only
    # one observed edge at a time and check the same comparison rejects it.
    refused = 0
    for call in required:
        try:
            require_calls(required, actual - {call})
        except AssertionError as error:
            assert call[0] in str(error)
            refused += 1
    assert refused == len(required)
    return dict(manifest_sha256=hashlib.sha256(manifest.read_bytes()).hexdigest(),
                bindings=len(wrappers), observed=len({name for name, _, _ in actual}),
                required=len(required), trace_omissions_refused=refused,
                cases=len({(trace, case) for _, trace, case in required}))

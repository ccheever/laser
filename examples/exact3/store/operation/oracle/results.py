"""Require an executed result for every selected K test, even on mutants."""
from pathlib import Path


def completed(report, path):
    assert report['test_report_version'] == 2 and not report['entry_errors']
    entry, = report['entries']
    assert Path(entry['path']) == path and entry['status'] == 'complete'
    outcomes = [test['status'] for test in entry['tests']]
    assert outcomes and len(outcomes) == report['passed'] + report['failed']
    assert outcomes.count('passed') == report['passed']
    assert outcomes.count('failed') == report['failed']
    assert report['ok'] == (report['failed'] == 0)
    return report


def allocation_refused(diagnostic):
    # Newer compilers include the module, function index and declaration line.
    import re
    return re.search(r'\bop_finish(?: \(function \d+\), declared on K line \d+:)? failed certify no_alloc\b',
                     diagnostic) is not None

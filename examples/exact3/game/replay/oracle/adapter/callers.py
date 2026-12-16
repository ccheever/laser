"""Guard individual call sites in the constructed overlay, including shared entries."""
from collections import Counter
from pathlib import Path
import re

manifest = Path('oracle/required-callers.tsv')


def reject_discard(code):
    # A statement that discards an answer is invisible to a call count.
    ignored = re.search(r'\blet\s+_\s*=\s*(?:\w+::)*(gr_\w+)\s*\(', code)
    if ignored:
        raise AssertionError(('discarded K answer', ignored[1]))


def sites(src):
    result = Counter()
    for path in [*sorted(src.rglob('*.rs')), Path('oracle/adapter/example.rs'),
                 Path('oracle/adapter/bindings.rs')]:
        code = re.sub(r'//[^\n]*', '', path.read_text())
        reject_discard(code)
        caller = '<module>'
        # The text entry points share a wrapper. Count both edges.
        for match in re.finditer(r'\bfn\s+(\w+)|\b(gr_\w+|unescape|escape)\s*\(', code):
            if match[1]:
                caller = match[1]
            else:
                result[path.name, caller, match[2]] += 1
    return result


def verify(src, evidence):
    expected = Counter()
    for line in manifest.read_text().splitlines():
        path, caller, name, n = line.split('\t')
        expected[path, caller, name] = int(n)
    actual = sites(src)
    if actual != expected:
        raise AssertionError(('overlay call sites changed', expected-actual, actual-expected))
    evidence['adapter_call_sites'] = sum(actual.values())
    search = (src/'search.rs').read_text()
    discarded, count = re.subn(
        r'grbindings::ffi::gr_frames_equal\([^;]+?\)\s*\.unwrap\(\)',
        lambda m: '{ let _ = ' + m[0] + '; l == r }', search)
    assert count == 1
    try:
        reject_discard(discarded)
    except AssertionError as error:
        assert error.args[0] == ('discarded K answer', 'gr_frames_equal')
        evidence['discard_control'] = 'gr_frames_equal'
    else:
        raise AssertionError('accepted a discarded K result')

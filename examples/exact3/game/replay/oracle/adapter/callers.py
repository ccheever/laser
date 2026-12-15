"""Guard individual call sites in the constructed overlay, including shared entries."""
from collections import Counter
from pathlib import Path
import re

manifest = Path('oracle/required-callers.tsv')


def sites(src):
    result = Counter()
    for path in [*sorted(src.rglob('*.rs')), Path('oracle/adapter/example.rs'),
                 Path('oracle/adapter/bindings.rs')]:
        code = re.sub(r'//[^\n]*', '', path.read_text())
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

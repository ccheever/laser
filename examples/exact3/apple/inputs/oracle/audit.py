"""Check the generated joins too, including Rust-derived replay functions."""
from collections import Counter
import re

def audit(source):
    names=Counter(re.findall(r'^(?:pub )?(?:fn|record|const|owner|sum) +(\w+)',source,re.M))
    duplicate=[n for n in names if names[n]>1]
    assert not duplicate,duplicate
    # Our comparisons only use literals. None needs the old dynamic needle form.
    for line in source.splitlines():
        if '.eq_at(' in line:
            for arg in re.findall(r'\.eq_at\([^,]+,\s*([^\s])',line):
                assert arg=='b',line
    assert 'Slice[i64]' not in source
    return source

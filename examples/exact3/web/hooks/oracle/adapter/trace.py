"""A skipped binding cannot count toward integration coverage."""
from pathlib import Path
import re

def required():
    return set(re.findall(r'^pub fn (web_\w+)\(',''.join(p.read_text() for p in Path('.').glob('*.lsrk')),re.M))

def check(calls):
    present=set(calls)
    return sorted(required()-present)

def skip_mutations(calls):
    # Dropping any one binding's observed returns must remove its coverage.
    seen=required()&set(calls)
    for entry in seen:
        assert entry in check(seen-{entry})
    return len(seen)

"""Assemble the portable compilation unit for full and per-fault checks."""
import re
from collections import Counter
from pathlib import Path

def audit(body, stack=65536):
    names=re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',body,re.M)
    duplicates=[s for s,n in Counter(names).items() if n>1]
    assert not duplicates,duplicates
    sizes=dict(u8=1,u32=4,i32=4,u64=8,i64=8)
    local=max((sizes[t]*int(n) for t,n in re.findall(r'FixedArray\[(\w+),\s*(\d+)\]',body)),default=0)
    assert local<stack,local
    # Keep additions to the historically sensitive forms visible for review.
    for line in body.splitlines():
        if '.eq_at(' in line:
            assert re.search(r'\.eq_at\([^,]+,\s*b"',line),line
        assert not re.search(r'\bf32\b|Slice\[i64\]|arena_new\(',line),line
    return dict(declarations=len(names),largest_local=local,stack=stack)

def join():
    sources=[Path(x+'.lsrk').read_text() for x in Path('order').read_text().split()]
    return '\n'.join(line.replace('pub fn op_', 'fn op_') for src in sources
                     for line in src.splitlines() if not line.startswith('from '))+'\n'

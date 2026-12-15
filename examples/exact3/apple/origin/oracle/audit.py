"""Check joined declarations before compiling and guard the observed ABI surface."""
from collections import Counter
import re

def joined(src):
    names=Counter(re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',src,re.M))
    duplicates=[name for name,n in names.items() if n>1]
    assert not duplicates,duplicates
    frames=[]
    for fn in re.split(r'^(?:pub )?fn ',src,flags=re.M):
        locals_=re.findall(r'\b(?:let|var) +\w+: *FixedArray\[([ufi]\d+), *(\d+)\]',fn)
        frames.append(sum(int(t[1:])//8*int(n) for t,n in locals_))
    assert max(frames)<65536
    return dict(declarations=len(names),max_numeric_locals_bytes=max(frames),
                signed_slices=src.count('Slice[i64]'),
                dynamic_eq_at=len(re.findall(r'\.eq_at\([^,\n]+,\s*(?!\s|b")',src)))

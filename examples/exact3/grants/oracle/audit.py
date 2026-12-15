"""Catch silent K lowering mistakes before invoking the pinned compiler."""
import re
from collections import Counter

def audit(source,verbose=True):
    # Strip strings before comments since URLs include double slashes.
    code=re.sub(r'b"(?:\\.|[^"\\])*"|//[^\n]*',lambda m:'b""' if m[0][0]=='b' else '',source)
    names=Counter(re.findall(r'^(?:pub )?(?:fn|const|sum|owner|record) +(\w+)',code,re.M))
    assert not [x for x,n in names.items() if n>1], 'duplicate joined name'
    builtins=set('as_slice read_u32_le or tail take as_mut_slice tail_mut as_u8 as_u32 as_u64 as_i64 return not if fixed_new and'.split())
    unknown=set(re.findall(r'\b(\w+)\s*\(',code))-set(names)-builtins
    assert not unknown, unknown
    assert not re.search(r'\b(?:f32|Slice\[i64\]|arena_new|eq_at|Arena\[)',code)
    largest=0
    for f in re.split(r'(?m)^(?:pub )?fn ',code)[1:]:
        size=sum(int(b)//8*int(c) for b,c in re.findall(r'var \w+: *FixedArray\[[ui](\d+), *(\d+)\]',f))
        largest=max(largest,size)
        assert size<32768, f.partition('(')[0]
    if verbose: print('checked',len(names),'joined symbols, largest local array total',largest)

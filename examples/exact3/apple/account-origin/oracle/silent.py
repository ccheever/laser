"""Scan the actual link unit. The compiler checks all call targets at build."""
from collections import Counter
import re

def examine(source):
    code=re.sub(r'b"(?:[^"\\]|\\.)*"','b""',source)
    names=Counter(re.findall(r'^(?:pub )?fn (\w+)',code,re.M))
    assert all(n==1 for n in names.values())
    assert not re.search(r'\bf32\b|Slice\[i64\]',code)
    dynamic=[]
    for line in code.splitlines():
        if '.eq_at(' in line and not re.search(r'\.eq_at\([^,]+,\s*b""',line):
            dynamic.append(line.strip())
    # Preserve vendor code. Both variable needles have equal and unequal
    # Rust inputs or cache tests, including equal-length distinct names.
    assert sorted(dynamic)==sorted([
        'if k==a and dst.eq_at(j+8,dst.tail(p+8).take(a)): return 0',
        'if end-begin==name.len and keys.eq_at(begin,name): return i',
    ]),dynamic
    sizes=[int(width)*int(n)//8 for width,n in re.findall(r'FixedArray\[[ui](\d+),\s*(\d+)\]',code)]
    assert max(sizes)<=16384
    return dict(functions=len(names),dynamic_eq_at=dynamic,largest_fixed_array_bytes=max(sizes))

"""Conservative checks for silent compiler miscompilations in these joins."""
from collections import Counter
import re

intrinsics = set("""arena_new as_i64 read_u16_le as_u8 as_u32 as_u64 at as_slice as_mut_slice eq_at
    fixed_new push read_u32_le read_u64_le tail take take_mut""".split())


def audit(src):
    # Keep a marker at each literal while dropping any calls in table bytes.
    code=re.sub(r'b"(?:[^"\\]|\\.)*"|//[^\n]*',lambda m:'"' if m[0][0]=='b' else '',src)
    names=re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner)\s+(\w+)',code,re.M)
    duplicates=[n for n,count in Counter(names).items() if count>1]
    if duplicates:
        raise ValueError(f"duplicate declarations {duplicates}")
    calls=set(re.findall(r'\b(\w+)\(',code))
    methods=set(re.findall(r'^\tfn (\w+)\(',code,re.M))
    missing=calls-set(names)-methods-intrinsics
    if missing:
        raise ValueError(f"unresolved calls {sorted(missing)}")
    for line in code.splitlines():
        if re.search(r'\.eq_at\([^,]*,(?!\s*")|Slice\[i64\]|\bf32\b|arena_new\((?!0\))|pub fn .*Arena\[',line):
            raise ValueError(f"unsupported lowering {line[:120]}")
    for fn in re.split(r'(?m)^(?:pub )?fn ',code):
        local=sum(int(n)*int(bits)//8 for bits,n in re.findall(r'FixedArray\[[ui](\d+),\s*(\d+)\]',fn))
        if local>8192:
            raise ValueError(f"large fixed locals {fn[:60]}")
    return src

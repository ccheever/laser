"""Fail closed on unreviewed calls and risky forms in this group's joins."""
from collections import Counter
import re

BUILTINS = set("""or and if return clz64 clz32 f64_to_f32 i64_to_f64 f32_to_bits
f64_to_bits as_i32 as_u8 as_u32 as_u64 as_i64 arena_new fixed_new""".split())
METHODS = set("""as_slice at tail read_u32_le take_mut eq_at take clear tail_mut
pop as_mut_slice push""".split())


def audit(source):
    # Hide byte strings (including generated vectors) before stripping comments.
    s = re.sub(r'b"(?:[^"\\]|\\.)*"', '@', source)
    s = re.sub(r'//.*', '', s)
    names = Counter(re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)', s, re.M))
    duplicate = [n for n, count in names.items() if count > 1]
    assert not duplicate, duplicate
    for dot, call in re.findall(r'(\.?)\b(\w+)\s*\(', s):
        assert call in (METHODS if dot else BUILTINS | names.keys()), call
    needles = re.findall(r'\.eq_at\s*\(', s)
    assert len(needles) == len(re.findall(r'\.eq_at\s*\([^,\n]+,\s*@\s*\)', s))
    assert not re.search(r'Slice\s*\[\s*i64\b|@export_abi\s+[^\n]*Arena\b|\barena_new\((?!0\))', s)
    # The only f32 operations admitted are on locals converted in base/number.
    assert not re.search(r'\bf32\b', s)
    for line in s.splitlines():
        if 'f64_to_f32' in line:
            assert re.fullmatch(r'\s*let \w+=f64_to_f32\(\w+\)', line)
    sizes = [int(bits)//8 * int(n) for bits,n in re.findall(r'FixedArray\[[uif](\d+),\s*(\d+)\]', s)]
    assert len(sizes) == s.count('FixedArray[') and max(sizes, default=0) <= 4096
    return dict(declarations=len(names), literal_needles=len(needles),
                largest_array_bytes=max(sizes, default=0))

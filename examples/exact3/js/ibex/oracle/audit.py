"""Deny known silent miscompilations before invoking Laser on each join."""
import collections
import re

STACK = 1 << 20
# Only intrinsics used in this crate, exercised on nonzero operands.
BUILTINS = set("""
as_slice as_mut_slice tail_mut take eq_at tail at as_u64 read_u64_le read_u16_le
fixed_new f64_from_bits as_u32 as_u8 read_u32_le as_i64 f64_to_i64_sat
""".split())


def scan(source):
    s = re.sub(r'b"(?:[^"\\]|\\.)*"|//[^\n]*', lambda m: 'b""' if m[0][0]=='b' else '', source)
    names = re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)', s, re.M)
    duplicates = [k for k,v in collections.Counter(names).items() if v != 1]
    assert not duplicates, duplicates
    calls = set(re.findall(r'\b([a-zA-Z_]\w*)\s*\(',s))-{'if','or','and','not','while','return'}
    missing = calls-set(names)-BUILTINS
    assert not missing, missing
    for line in s.splitlines():
        if '.eq_at(' in line:
            assert line.count('.eq_at(')==len(re.findall(r'\.eq_at\([^,]+,\s*b""\s*\)',line)),line
    assert not re.search(r'\bf32\b|Slice\[i64\]|arena_new\(|edit \w+: Arena\[',s)
    largest = 0
    for fn in re.split('(?m)^(?:pub )?fn ',s):
        frame = sum(int(bits)//8 * int(n) for bits,n in
                    re.findall(r'FixedArray\[[iuf](\d+),\s*(\d+)\]',fn))
        largest=max(largest,frame)
    assert largest < STACK//2, largest
    return dict(names=len(names),call_names=len(calls),max_local_array_bytes=largest)


def self_test():
    for bad in ['fn a():\n\treturn x.eq_at(0, word)', 'fn a():\n\treturn missing()',
                'const A: u32=1\nconst A: u32=2', 'fn a(x: f32)', 'fn a(x: Slice[i64])',
                'fn a():\n\tvar t: FixedArray[u64, 100000]=fixed_new()']:
        try:
            scan(bad)
        except AssertionError:
            continue
        raise ValueError(bad)

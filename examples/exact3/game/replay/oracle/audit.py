"""Preflight the actual K joins, including generated tests, before lowering."""
from collections import Counter
import re

# Names checked against the pinned pure builtin registry, K casts and
# container methods. This small explicit set makes a misspelling a failure.
BUILTINS = set("""
as_u8 as_u32 as_u64 as_i32 as_i64 fixed_new arena_new
clz32 clz64 f32_to_bits f64_to_bits f64_to_f32 i64_to_f64
""".split())
METHODS = set("""
at as_slice as_mut_slice pop push tail tail_mut take take_mut read_u16_le
read_u32_le read_u64_le eq_at
""".split())


def scan(source):
    code = re.sub(r'b"(?:\\.|[^"\\])*"|//[^\n]*',
                  lambda m: 'b""' if m[0][0]=='b' else '', source)
    names = re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',code,re.M)
    repeats = [name for name,n in Counter(names).items() if n>1]
    if repeats:
        raise ValueError(('duplicate names',repeats))
    calls = set(re.findall(r'(?<![\w.])(\w+)\(',code))
    declared = set(re.findall(r'\bfn (\w+)\(',code))
    methods = set(re.findall(r'\.(\w+)\(',code))
    missing = (calls-declared-set(names)-BUILTINS) | (methods-METHODS)
    if missing:
        raise ValueError(('unknown call',sorted(missing)))
    for pattern in (
        r'\.eq_at\([^,\n]*,(?!\s*b""\s*\))', r'Slice\[i64\]',
        r'arena_new\((?!0\))',r'@export_abi\s+pub fn [^\n]*Arena\[',
        r'\bconst \w+: f32', r'(?m)^\s*(?:let|var) \w+: f32\s*=.*[+*/-]',
    ):
        hit = re.search(pattern,code)
        if hit:
            raise ValueError(('unsafe K form',hit[0]))
    largest = 0
    for body in re.split(r'(?m)^(?:pub )?fn ',code):
        size = sum(int(bits)//8*int(n) for bits,n in re.findall(
            r'\bvar \w+: FixedArray\[[uif](\d+),\s*(\d+)\]',body))
        largest=max(largest,size)
    if largest>8192:
        raise ValueError(('lend workspace as a slice',largest))
    return dict(names=len(names), max_local_array_bytes=largest)


def controls():
    for bad in ('a.eq_at(0, wrong)', 'if missing(): return true',
                'if a.missing(): return true', 'const A: u8=1\nconst A: u8=2',
                'const ONE: f32=1.0','Slice[i64]', 'var a: FixedArray[u64, 9000]',
                'arena_new(12)', '@export_abi\npub fn x(edit a: Arena[X]) -> bool:'):
        try:
            scan(bad)
        except ValueError:
            continue
        raise AssertionError(bad)

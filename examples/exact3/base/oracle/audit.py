"""Fail closed on the silent K lowering hazards in WORKAROUNDS 01–08."""
from collections import Counter
from pathlib import Path
import re

# K intrinsics and methods used by the published modules. Any new spelling
# requires a review against laser-ir builtins and K lowering, even in guards.
known = set("""as_u8 as_u32 as_u64 as_i64 fixed_new arena_new f64_from_bits
    f64_to_bits i64_to_f64 f64_to_f32 f32_to_bits clz32 clz64
    .read_u32_le .read_u64_le .at .as_slice .as_mut_slice .take .take_mut
    .tail .tail_mut .push .pop""".split())
reserved = set("""out in inout var let fn type const extern use pub true false move project
    with give for while if else match return fail try tailcall break continue comptime""".split())


def audit(paths, expected=None):
    names = Counter()
    calls = set()
    sizes = {}
    for path in paths:
        code = re.sub(r'b"(?:[^"\\]|\\.)*"|//[^\n]*', '', path.read_text())
        assert not re.search(r'\.eq_at\s*\(|:\s*f32\b|Slice\[i64\]|arena_new\((?!0\))', code), path
        assert not re.search(r'(?m)^pub fn [^\n]*Arena\[', code), path
        names.update(re.findall(r'(?m)^(?:pub )?(?:fn|const|record|sum|owner) (\w+)', code))
        calls.update(re.findall(r'(\.?\w+)\(', code))
        for block in re.findall(r'(?m)^(?:pub )?(?:record|sum) \w+:\n((?:[ \t].*\n)+)', code):
            assert not reserved.intersection(re.findall(r'(?m)^\s*(\w+)', block)), path
        # Count declared local arrays, including all branches, per function.
        for body in re.split(r'(?m)^(?:pub )?fn ', code)[1:]:
            size = 0
            for ty, n in re.findall(r'var \w+:\s*FixedArray\[(\w+),\s*(\d+)\]', body):
                size += {'u8':1,'u32':4,'i32':4,'u64':8,'i64':8}[ty]*int(n)
            sizes[body.split('(')[0]] = size
    duplicates = {n:v for n,v in names.items() if v > 1}
    assert duplicates == (expected or {}), duplicates
    assert not calls - names.keys() - known, calls - names.keys() - known
    assert max(sizes.values()) < 8192
    return dict(duplicate_names=duplicates, files=len(paths), names=len(names), calls=len(calls),
                largest_local_array_sum=max(sizes.values()))


def snapshots(modules):
    results = {n:audit(sorted((Path('snapshot') / n).glob('*.lsrk')), {'base_nibble':2} if n=='003' else {}) for n in ('001','002','003')}
    results['current'] = audit([Path(n+'.lsrk') for n in modules + ['fields']])
    return results

"""Conservative checks for silently accepted K in a joined module."""
from collections import Counter
import re

# IR casts, arithmetic intrinsics, array/arena and slice primitives used here.
primitives = set("""and or if return match arena_new fixed_new as_u8 as_u32 as_u64
as_i32 as_i64 clz32 clz64 f32_from_bits f32_to_bits f64_from_bits f64_to_bits
f64_to_f32 f64_to_i32_sat i64_to_f64 u32_to_f64""".split())
methods = set("as_mut_slice as_slice at clear fill pop push read_u32_le tail take".split())

def audit(text, wasm=False):
    body = re.sub(r'b"(?:[^"\\]|\\.)*"|//[^\n]*', ' ', text)
    defs = re.findall(r'(?m)^\t?(?:pub )?(?:fn|const|record|sum|owner)\s+(\w+)', body)
    names = Counter(defs)
    repeats = [k for k, n in names.items() if n > 1]
    assert not repeats, repeats
    calls = set(re.findall(r'(?<!\.)\b(\w+)\s*\(',body))
    missing = calls - names.keys() - primitives
    assert not missing, missing
    unknown = set(re.findall(r'\.(\w+)\s*\(',body)) - methods
    assert not unknown, unknown
    # No eq_at calls or i64 slices. The only f32 arithmetic in the numeric
    # snapshot is a/b and a*b with both operands converted to locals.
    assert not re.search(r'Slice\[\s*i64\s*\]|@export_abi\s+[^\n]*Arena\[',body)
    for line in body.splitlines():
        if re.search(r'\bf32(?:_|\b)',line) and re.search(r'\d+\.\d+',line):
            assert re.fullmatch(r'\s*let \w+: f32=\d+\.\d+',line), line
    sizes = re.findall(r'var \w+: FixedArray\[(\w+),\s*(\w+)\]',body)
    if wasm:
        total = sum(int(n)*dict(u8=1,u32=4,u64=8)[ty] for ty,n in sizes)
        assert total <= 4096, total
    return dict(declarations=len(defs),calls=len(calls),methods=len(set(re.findall(r'\.(\w+)\(',body))),
                local_arrays=len(sizes), wasm_local_bytes=total if wasm else None)

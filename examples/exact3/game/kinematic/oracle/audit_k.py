"""Reject silent K miscompilations before generating any code."""
import collections
import re

# Language forms and the builtins used in this join. Extend only after checking
# the compiler's builtin table or a differential that distinguishes zero.
KNOWN = set("""if and or not return false true while
as_i32 as_i64 i64_to_f64 clz32 clz64 as_mut_slice as_slice as_u32 as_u64 as_u8 at
f32_from_bits f32_sqrt f32_to_bits f32_to_f64 f64_from_bits f64_to_bits f64_round
f64_sqrt f64_to_f32 f64_to_i32_sat f64_to_i64_sat fixed_new read_u32_le
read_u64_le tail tail_mut take take_mut u32_to_f64""".split())

def audit(source):
    code=re.sub(r'b"(?:[^"\\]|\\.)*"','BYTES',source)
    code=re.sub(r'//[^\n]*','',code)
    names=collections.Counter(re.findall(r'^(?:pub )?(?:fn|sum|owner|record|const) (\w+)',code,re.M))
    duplicates=[k for k,v in names.items() if v>1]
    unknown=set(re.findall(r'\b(\w+)\s*\(',code))-names.keys()-KNOWN
    assert not duplicates,duplicates
    assert not unknown,unknown
    assert not re.search(r'Slice\[i64\]|Arena\[',code)
    for needle in re.findall(r'\.eq_at\([^,]+,\s*([^)]*)\)',code):
        assert needle.strip()=='BYTES',needle
    sizes={'KinHitRow':64,'KinMotionRow':24,'f32':4,'u32':4,'u8':1,'i32':4,'u64':8,'i64':8,'f64':8}
    frames=[sum(sizes[t]*int(n) for t,n in re.findall(r'FixedArray\[(\w+),\s*(\d+)\]',fn))
            for fn in re.split(r'^(?:pub )?fn ',code,flags=re.M)]
    assert max(frames)<524288, max(frames)
    return dict(declarations=len(names),unresolved=sorted(unknown),duplicates=duplicates,
                largest_fixed_locals_bytes=max(frames),wasm_stack_bytes=1048576)

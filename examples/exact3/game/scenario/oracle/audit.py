"""Fail closed on silent compiler hazards in the fixed source join."""
from collections import Counter
import re

# All non-declared calls in this join, checked against the pinned builtins
# and array/slice operations. A new spelling needs an explicit review.
primitives=set('''as_u8 as_u32 as_i32 as_u64 as_i64 clz32 clz64 f32_from_bits
    f32_to_bits f64_to_bits f32_to_f64 i64_to_f64 u32_to_f64 f64_to_f32
    f64_to_i32_sat f64_to_i64_sat fixed_new read_u32_le read_u64_le
    as_mut_slice as_slice take take_mut tail tail_mut and or not if return'''.split())

def audit(src):
    text=re.sub(r'//[^\n]*|b"(?:[^"\\]|\\.)*"','',src)
    decl=re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) (\w+)',text,re.M)
    duplicate=[k for k,n in Counter(decl).items() if n>1]
    assert not duplicate,duplicate
    allowed=set(re.findall(r'^(?:pub )?(?:fn|record) (\w+)',text,re.M))
    calls=set(re.findall(r'\b(\w+)\s*\(',text))
    assert not calls-allowed-primitives,calls-allowed-primitives
    assert not re.search(r'\beq_at\s*\(|Slice\[i64\]|Arena\[|arena_new\(',text)
    # Conservative sum of fixed buffers per frame, including test helpers.
    layouts={k+str(w):(w//8,w//8) for k in 'iuf' for w in (8,16,32,64)}
    def align(n,a): return (n+a-1)//a*a
    for record,fields in re.findall(r'^(?:pub )?record (\w+):\n((?:[ \t].*\n)+)',text,re.M):
        size,alignment=0,1
        for _,kind in re.findall(r'^\s*(\w+):\s*(\w+)\s*$',fields,re.M):
            width,a=layouts[kind]
            size=align(size,a)+width
            alignment=max(alignment,a)
        if size: layouts[record]=(align(size,alignment),alignment)
    frames={}
    for name,body in re.findall(r'^(?:pub )?fn (\w+)\(.*?\n((?:[ \t].*\n|\n)*)',text,re.M):
        frames[name]=sum(layouts[kind][0]*int(n) for kind,n in
            re.findall(r'var \w+:\s*FixedArray\[(\w+),\s*(\d+)\]',body))
    assert max(frames.values())<=4096,sorted(frames.items(),key=lambda x:-x[1])[:3]
    return dict(declarations=len(decl),largest_local_arrays_bytes=max(frames.values()))

def float_literals(src):
    # All local arithmetic with a floating literal, including f64, is explicit.
    text=re.sub(r'//[^\n]*|b"(?:[^"\\]|\\.)*"','',src)
    risky=[l for l in text.splitlines() if re.search(r'[+*/-]\s*\d+\.\d+|\d+\.\d+\s*[+*/-]',l)]
    assert not risky,risky

"""Reject the silent miscompilations listed in WORKAROUNDS 01–08."""
import re
from collections import Counter

BUILTINS=set("arena_new fixed_new clz64 as_u32 as_u64 as_i32 as_i64 as_u8 f64_from_bits f32_from_bits f64_to_bits i64_to_f64 f64_to_i64_sat f32_to_bits f64_to_f32 f32_to_f64 clz32".split())
METHODS=set("push pop as_slice as_mut_slice tail take tail_mut take_mut read_u16_le read_u32_le read_u64_le".split())

def audit(source):
    # Check portable dynamic storage and forbid exporting owners. Strip strings
    # before looking up calls so a JSON payload cannot declare a function.
    s=re.sub(r'b?"(?:\\.|[^"\\])*"|//[^\n]*','',source)
    names=Counter(re.findall(r'(?m)^(?:pub )?(?:record|fn|sum|owner|const) +(\w+)',s))
    duplicates=[k for k,v in names.items() if v>1]
    assert not duplicates,duplicates
    functions=set(re.findall(r'(?m)^(?:pub )?(?:record|fn) +(\w+)',s))
    calls=set(re.findall(r'(?<![.\w])(\w+)\s*\(',s))
    methods=set(re.findall(r'\.(\w+)\s*\(',s))
    assert not calls-functions-BUILTINS-{'if','return','and','or','not','while'},calls-functions-BUILTINS
    assert not methods-METHODS,methods-METHODS
    assert not re.search(r'Slice\s*\[\s*i64|Pool\s*\[',s)
    assert not re.search(r'@export_abi\s+pub fn [^\n]*Arena',s)
    assert not re.search(r'arena_new\((?!0\))',s)
    for line in s.splitlines():
        if re.search(r'\bf32\b',line):
            assert re.fullmatch(r'\s*let \w+: f32=\d+\.\d+\s*',line),line
    arrays=[]
    for fn in re.split(r'(?m)^(?:pub )?fn ',s):
        arrays.append(sum(int(w)//8*int(n) for w,n in
            re.findall(r'FixedArray\[[uif](\d+),\s*(\d+)\]',fn)))
    assert max(arrays)<=4096,max(arrays)
    return dict(names=len(names),calls=len(calls),methods=sorted(methods),max_local_array_bytes=max(arrays))

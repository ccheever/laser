"""Reject known silent lowering errors on the actual joined program."""
import collections
import re

BUILTINS = set("""
as_u8 as_u32 as_u64 as_i32 as_i64 fixed_new clz32 clz64 tail_mut at as_mut_slice as_slice tail take
read_u32_le read_u64_le eq_at f32_from_bits f32_to_bits f32_to_f64 f32_sqrt
f64_from_bits f64_to_bits f64_to_f32 f64_sqrt f64_to_i32_sat f64_to_i64_sat
u32_to_f64 i32_to_f64 i64_to_f64
""".split())

def audit(src):
    # Mask byte strings first, including their escapes and embedded //.
    src = re.sub(r'b"(?:[^"\\]|\\.)*"|//[^\n]*', lambda m: 'b""' if m[0][0]=='b' else '', src)
    names = collections.Counter(re.findall(r'^(?:pub )?(?:fn|record|sum|owner|const) +(\w+)',src,re.M))
    duplicate = [n for n,c in names.items() if c>1]
    unknown = set(re.findall(r'\b(\w+)\(',src)) - names.keys() - BUILTINS
    assert not duplicate and not unknown, (duplicate,unknown)
    assert not re.search(r'Slice\[\s*i64\s*\]|arena_new\s*\(',src)
    # The shared expander uses a dynamic needle. Check both guards in
    # order before allowing this one bounded comparison on the new compiler.
    bounded = 'if at>s.len: return false\n\tif token.len>s.len-%at: return false\n\treturn s.eq_at(at,token)'
    src=src.replace(bounded, 'return true')
    for line in src.splitlines():
        for args in re.findall(r'\.eq_at\(([^)]*)\)',line):
            assert re.fullmatch(r'[^,]+,\s*b""',args), line
    for fn in re.split(r'^(?:pub )?fn ',src,flags=re.M):
        size=sum(int(bits)//8*int(n) for bits,n in re.findall(r'FixedArray\[[iuf](\d+),\s*(\d+)\]',fn))
        assert size<=4096,fn[:80]
    return len(names)

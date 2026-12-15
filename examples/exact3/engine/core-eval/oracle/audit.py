"""Guard against silent lowering errors in the pinned compiler."""
import collections
import re
import sys
from pathlib import Path

builtins = set("""as_i32 i32_to_f64 u32_to_f64 f64_to_i32_sat f64_round f32_from_bits f32_to_f64 f32_sqrt f64_sqrt
as_i64 as_mut_slice as_slice as_u32 as_u64 as_u8 clz32 clz64
f32_to_bits f64_from_bits f64_to_bits f64_to_f32 f64_to_i64_sat fixed_new
i64_to_f64 read_u16_le read_u32_le read_u64_le tail take""".split())
for filename in sys.argv[1:]:
    src = Path(filename).read_text()
    src = re.sub(r'b"(?:[^"\\]|\\.)*"|//.*', 'literal', src)
    names = collections.Counter(re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) (\w+)',src,re.M))
    duplicates = [k for k,v in names.items() if v>1]
    assert not duplicates, duplicates
    missing = set(re.findall(r'\b(\w+)\(',src)) - names.keys() - builtins
    assert not missing, missing
    assert not re.search(r'\bSlice\[i64\]|\beq_at\(|\d(?:_?f32)\b',src)
    for body in re.split(r'^(?:pub )?fn ',src,flags=re.M):
        size = sum(int(bits)*int(n)//8 for bits,n in re.findall(r'FixedArray\[[iuf](\d+), *(\d+)\]',body))
        assert size < 65536, (body.split('(')[0],size)

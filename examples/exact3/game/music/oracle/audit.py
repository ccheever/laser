"""Reject calls missing from a particular build, including conditionals."""
from pathlib import Path
from collections import Counter
import re,sys
builtins=set("""arena_new as_i32 as_i64 as_mut_slice as_slice as_u32 as_u64 as_u8
at clear f32_from_bits f32_to_bits f32_to_f64 f64_from_bits f64_round f64_sqrt
f64_to_bits f64_to_f32 f64_to_i32_sat f64_to_i64_sat fill fixed_new i32_to_f64
i64_to_f64 pop push read_u32_le read_u64_le shr_arith tail tail_mut take take_mut
u32_to_f64""".split())
for mod in sys.argv[2:]:
    src=(Path(sys.argv[1])/(mod+'.lsrk')).read_text()
    src=re.sub(r'//.*|b"[^"]*"','',src)
    names=Counter(re.findall(r'^(?:pub )?(?:fn|record|const|sum|owner) +(\w+)',src,re.M))
    duplicates=[n for n,c in names.items() if c>1]
    missing=set(re.findall(r'\b(\w+)\(',src))-names.keys()-builtins
    if duplicates or missing:sys.exit(f'{mod}: duplicate {duplicates}, unresolved {sorted(missing)}')
    if re.search(r'\.eq_at\(|Slice\[i64\]|arena_new\((?!0\))|@export_abi\s+pub fn [^\n]*Arena\[',src):
        sys.exit(f'{mod}: unsupported comparison, slice, arena limit or ABI')
print(f'{len(sys.argv)-2} joined modules checked for unresolved and duplicate names')

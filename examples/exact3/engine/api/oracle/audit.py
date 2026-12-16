"""Fail closed on unresolved K names, duplicate declarations and known lowering hazards."""
import re
import sys
from pathlib import Path
from collections import Counter

# Builtins and view operations actually exercised on both targets by this crate.
known = set("""as_u8 as_u32 as_u64 as_i64 f64_to_f32 i64_to_f64 f32_from_bits f64_from_bits
f32_to_bits f64_to_bits fixed_new clz32 clz64 as_slice as_mut_slice tail_mut take take_mut
tail at set arena_new push read_u32_le read_u64_le""".split())
text = Path(sys.argv[1]).read_text()
source = re.sub(r'b"(?:[^"\\]|\\.)*"', 'BYTES', text)
source = re.sub(r'//[^\n]*','',source)
decls = Counter(re.findall(r'^(?:pub )?(?:fn|record|const|sum|owner) (\w+)',source,re.M))
duplicates = [k for k,v in decls.items() if v>1]
unknown = set(re.findall(r'\b(\w+)\(',source))-set(decls)-known
assert not duplicates, duplicates
assert not unknown, unknown
assert not re.search(r'\.eq_at\(', source), 'use explicit checked byte loops'
assert not re.search(r'Slice\[i64\]',source)
# Allow local, growable byte and index arenas and lending initialized
# contents. Keep fixed budgets and arena handles off the public ABI.
for line in source.splitlines():
    if line.startswith('fn ') and 'Arena[u32]' in line: continue
    if 'Arena[' in line or 'arena_new(' in line:
        assert re.fullmatch(r'\s*var \w+: Arena\[u(?:8|32)\]=arena_new\(0\)',line),line
for kind,n in re.findall(r'FixedArray\[(\w+),\s*(\d+)\]',source):
    width={'EaInventoryRow':28,'EaFamily':8,'EaProtocolRow':16,'EaEffectCounts':12}.get(kind)
    if width is None: width=int(kind[1:])//8
    assert int(n)*width<=4096,(kind,n)
# Reject mixed literal arithmetic outside the audited numeric library (f64).
for function in re.split(r'^(?:pub )?fn ',source,flags=re.M)[1:]:
    if function.startswith("base_"): continue
    assert not re.search(r'\d+\.\d+\s*[+*/-]|[\w)]\s*[+*/-]\s*\d+\.\d+', function), function[:80]
print('K declarations checked',len(decls))

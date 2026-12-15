"""Check the joined K before compilation, including the native transfer module."""
import collections
import re
import sys
from pathlib import Path

modules = [Path(f).read_text() for f in sys.argv[1:]]
# Deliberate capacity faults are confined to the private probes.
assert not re.search(r'arena_new\((?!0\))', modules[0])
for probes in modules[1:]:
    assert not re.search(r'arena_new\((?!(?:0|1|3|5|23|32|38|cap)\))', probes)
text = '\n'.join(modules)
src = re.sub(r'b"(?:[^"\\]|\\.)*"|//[^\n]*', '', text)
names = collections.Counter(re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) (\w+)', src, re.M))
duplicates = [n for n, count in names.items() if count > 1]
assert not duplicates, duplicates
# Only the builtins and methods actually used here. Review additions against
# laser-ir/src/builtins.rs and add a positive witness when adding a name.
builtins = set('''arena_new as_i64 as_u32 as_u64 as_u8 clz32 clz64 f32_to_bits
f64_from_bits f64_to_bits f64_to_f32 f64_to_i64_sat fixed_new i64_to_f64
u32_to_f64 fill pop push tail tail_mut take as_slice as_mut_slice'''.split())
calls = set(re.findall(r'\b(\w+)\(', src))
unknown = calls - names.keys() - builtins
assert not unknown, unknown
for pattern in (r'\.eq_at\(', r'Slice\[i64\]',
                r'@export_abi\s+(?:pub )?fn [^(]+\([^)]*Arena\[',
                r'\bconst \w+:\s*f32', r'\b(?:out|default|inout|extern|move):'):
    assert not re.search(pattern, src), pattern
# No typed single precision variables or literal arithmetic in the module.
for line in src.splitlines():
    if 'f32' in line:
        assert not re.search(r'\d+\.\d+|:\s*f32\b', line), line
sizes = {'u8':1, 'u32':4, 'u64':8, 'i32':4, 'i64':8, 'f32':4, 'f64':8}
largest = 0
for fn in re.split(r'(?m)^(?:pub )?fn ', src):
    frame = sum(sizes[t]*int(n) for t,n in re.findall(r'var \w+: FixedArray\[(\w+), *(\d+)\]', fn))
    largest = max(largest, frame)
assert largest < 65536, largest
print(f'Checked {len(names)} declarations, {len(calls)} call names and up to {largest} local array bytes per function')

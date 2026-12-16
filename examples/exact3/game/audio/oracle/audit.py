"""Reject known silent miscompilations before testing a joined K module."""
from collections import Counter
from pathlib import Path
import re
import sys

# Names from laser-ir builtins.rs plus the K casts and view operations used here.
builtins = set("""as_i32 as_i64 as_u32 as_u64 as_u8 as_mut_slice as_slice at
clz32 clz64 f32_from_bits f32_sqrt f32_to_bits f32_to_f64 f64_from_bits
f64_sqrt f64_to_bits f64_to_f32 f64_to_i32_sat f64_to_i64_sat fixed_new
i32_to_f64 i64_to_f64 read_u64_le tail tail_mut take take_mut u32_to_f64""".split())

def audit(src):
    src = re.sub(r'b"(?:\\.|[^"\\])*"|//[^\n]*', '', src)
    names = Counter(re.findall(r'^(?:pub )?(?:fn|record|sum|owner|const) +(\w+)',src,re.M))
    dup = [n for n,count in names.items() if count>1]
    unknown = set(re.findall(r'\b(\w+)\(',src))-set(names)-builtins
    if dup or unknown:
        raise ValueError(f'duplicates {dup}, unresolved {sorted(unknown)}')
    # Audio compares bytes explicitly. No eq_at or Arena is required.
    if re.search(r'\beq_at\(|\b(?:Mut)?Slice\[i64\]|\bArena\[',src):
        raise ValueError('unsupported byte comparison or storage')
    for name in re.findall(r'^const (\w+):\s*f32',src,re.M):
        for line in src.splitlines():
            if re.search(r'\b'+name+r'\b',line) and not (
                line.startswith('const ') or re.fullmatch(r'\s*let \w+: f32='+name,line)):
                raise ValueError('unbound f32 constant '+line)
    sizes = {'u8':1,'u32':4,'i32':4,'f32':4,'u64':8,'f64':8,'i64':8}
    frames = [sum(sizes[t]*int(n) for t,n in re.findall(r'FixedArray\[(\w+),\s*(\d+)\]',fn))
              for fn in re.split(r'^(?:pub )?fn ',src,flags=re.M)]
    if max(frames)>1024*1024:
        raise ValueError('local frame exceeds 1 MiB')
    print(f'{len(names)} declarations, no unresolved calls, max fixed local payload {max(frames)} B')

if __name__=='__main__':
    audit(Path(sys.argv[1]).read_text())

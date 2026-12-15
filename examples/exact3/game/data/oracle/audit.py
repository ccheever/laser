"""Reject known silent lowering hazards in the actual joined translation unit."""
import collections
from pathlib import Path
import re
import sys

s=Path(sys.argv[1]).read_text()
s=re.sub(r'b"(?:[^"\\]|\\.)*"|//[^\n]*',lambda m:'BYTES' if m[0][0]=='b' else '',s)
names=collections.Counter(re.findall(r'^(?:pub )?(?:fn|const|sum|record|owner) +(\w+)',s,re.M))
duplicates=[k for k in names if names[k]>1]
builtins=set('clz64 as_i32 as_i64 as_u32 as_u64 as_u8 as_mut_slice as_slice at eq_at fixed_new read_u32_le read_u64_le tail take take_mut'.split())
missing=set(re.findall(r'\b(\w+)\(',s))-set(names)-builtins
if duplicates or missing:
    sys.exit(f'duplicate definitions {duplicates}, unknown calls {sorted(missing)}')
for line,t in enumerate(s.splitlines(),1):
    if re.search(r'\bSlice\[i64\]|\bf32\b|\b[Aa]rena\b|arena_new\(',t):
        sys.exit(f'check nonportable type at {line}')
    for arg in re.findall(r'\.eq_at\([^,]+,\s*([^)]*)',t):
        if arg.strip()!='BYTES':
            sys.exit(f'dynamic eq_at at {line}')
# Conservative bound even if each nonrecursive procedure were on the stack.
width={'8':1,'16':2,'32':4,'64':8}
locals_bytes=sum(width[w]*int(n) for w,n in re.findall(r'\bvar \w+:\s*FixedArray\[[uif](\d+),\s*(\d+)\]',s))
if locals_bytes>524288:
    sys.exit('local arrays exceed half of the 1 MiB Wasm stack')
print('audited',len(names),'declarations, local array bytes',locals_bytes)

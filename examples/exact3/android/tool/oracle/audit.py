"""Review the actual joined program, including the dependency modules in use."""
import re
from collections import Counter

def scan(source):
    declarations=re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',source,re.M)
    duplicates=[name for name,n in Counter(declarations).items() if n>1]
    if duplicates: raise ValueError(duplicates)
    widths={'u8':1,'u32':4,'u64':8,'i32':4,'i64':8,'f32':4,'f64':8}
    frames={}
    for fn in re.split(r'(?m)^(?:pub )?fn ',source)[1:]:
        name=fn.split('(',1)[0]
        frames[name]=sum(widths.get(kind,0)*int(count) for kind,count in
            re.findall(r'var \w+: *FixedArray\[(\w+), *(\d+)\]',fn))
    needles=[l for l in source.splitlines() if re.search(r'\.eq_at\([^,]+,\s*(?!\s*b")\S',l)]
    return dict(declarations=len(declarations),duplicates=duplicates,nonliteral_needles=len(needles),
        max_numeric_local_array_bytes=max(frames.values()),signed_slices=source.count('Slice[i64]'),
        float32_types=len(re.findall(r'\bf32\b',source)))

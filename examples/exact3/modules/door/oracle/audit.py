"""Audit the assembled translation units, including their vendored code."""
import collections, re

def audit(src):
    names=re.findall(r'(?m)^(?:pub )?(?:fn|const|record|sum|owner) +([A-Za-z_]\w*)',src)
    duplicates=[n for n,count in collections.Counter(names).items() if count>1]
    assert not duplicates, duplicates
    # Door has no floating point f32 arithmetic, dynamic eq_at needles,
    # nonzero arena budgets or exported arena arguments.
    for pattern in [r'\.eq_at\([^,]+,(?!\s*b")', r'\bf32\b', r'Slice\[i64\]',
                    r'arena_new\((?!0\))',r'pub fn .*\(.*Arena\[']:
        match=re.search(pattern,src)
        assert not match,match
    widths={'u8':1,'u32':4,'i32':4,'f32':4,'u64':8,'i64':8,'f64':8}
    frames=[]
    for body in re.split(r'(?m)^(?:pub )?fn ',src):
        frames.append(sum(widths[t]*int(n) for t,n in re.findall(
            r'\b(?:var|let) \w+:\s*FixedArray\[(\w+),\s*(\d+)\]',body)))
    assert max(frames)<8192, max(frames)
    return dict(unique_declarations=len(names),max_local_array_bytes=max(frames))

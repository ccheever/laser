"""Check the ordered join for silent compiler hazards before lowering."""
from pathlib import Path
import collections, re, sys
for file in sys.argv[1:]:
    source=Path(file).read_text()
    names=re.findall(r'^(?:pub )?(?:fn|record|sum|owner|const)\s+(\w+)',source,re.M)
    repeats=[k for k,v in collections.Counter(names).items() if v>1]
    if repeats: raise ValueError((file,repeats))
    # Shared types include float fields. No Pages code computes with
    # floats, passes signed slices or uses a nonportable arena.
    code=re.sub(r'//[^\n]*', '', source)
    body=re.sub(r'^\s*\w+: f32\s*$', '', code, flags=re.M)
    for pattern in (r'\bf32\b',r'\bSlice\[i64\]',r'\beq_at\(',r'\bArena\[',r'\barena_new\('):
        hit=re.search(pattern,body)
        if hit: raise ValueError((file,"review compiler-sensitive use",hit.group()))

    sizes=[]
    for f in re.split(r'^(?:pub )?fn ',source,flags=re.M):
        sizes.append(sum((int(w)//8)*int(n) for w,n in
                    re.findall(r'FixedArray\[[uif](\d+),\s*(\d+)\]',f)))
    assert max(sizes)<65536
    print(file,len(names),'unique names, max local array bytes per function',max(sizes))

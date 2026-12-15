"""Check the ordered join for silent compiler hazards before lowering."""
from pathlib import Path
import collections, re, sys
for file in sys.argv[1:]:
    source=Path(file).read_text()
    names=re.findall(r'^(?:pub )?(?:fn|record|sum|owner|const)\s+(\w+)',source,re.M)
    repeats=[k for k,v in collections.Counter(names).items() if v>1]
    if repeats: raise ValueError((file,repeats))
    # The pages implementation has no floating arithmetic or arenas.
    sizes=[]
    for f in re.split(r'^(?:pub )?fn ',source,flags=re.M):
        sizes.append(sum((int(w)//8)*int(n) for w,n in
                    re.findall(r'FixedArray\[[uif](\d+),\s*(\d+)\]',f)))
    assert max(sizes)<65536
    print(file,len(names),'unique names, max local array bytes per function',max(sizes))

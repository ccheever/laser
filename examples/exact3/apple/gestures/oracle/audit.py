"""Check the actual join, including the byte helper and the motion dependency."""
from collections import Counter
from pathlib import Path
import re

def snapshots():
    root=Path("../../base/snapshot")
    published=sorted(x for x in root.iterdir() if x.is_dir() and x.name.isdigit())
    newest=published[-1]
    results={}
    for folder in Path("vendor").rglob("base"):
        for source in sorted(folder.rglob("*.lsrk")):
            rel=source.relative_to(folder)
            matches=[s.name for s in published if (s/rel).exists() and (s/rel).read_bytes()==source.read_bytes()]
            print(source,"snapshot",matches,flush=True)
            if newest.name not in matches: raise ValueError(f"{source} differs from {newest.name}")
            results[str(source)]=matches
    assert results
    return results

def inspect(code):
    names=re.findall(r'^(?:pub )?(?:fn|record|owner|sum|const) +(\w+)',code,re.M)
    duplicates=[name for name,n in Counter(names).items() if n>1]
    assert not duplicates,duplicates
    sizes={'u8':1,'u32':4,'i32':4,'i64':8,'u64':8,'f64':8,'f32':4}
    arrays=[sizes[t]*int(n) for t,n in re.findall(r'FixedArray\[(\w+),\s*(\d+)\]',code)]
    return dict(declarations=len(names),duplicate_names=duplicates,
                dynamic_needles=len(re.findall(r'\.eq_at\([^,]+,(?!\s*b")',code)),
                signed_slices=code.count("Slice[i64]"),float32=len(re.findall(r'\bf32\b',code)),
                largest_local_bytes=max(arrays,default=0))

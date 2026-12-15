"""Conservative checks for silent compiler hazards in the ordered join."""
import re
from collections import Counter
from pathlib import Path

BUILTINS=set("as_u32 as_u64 as_u8 as_i32 as_i64 as_slice as_mut_slice fixed_new read_u32_le read_u64_le tail tail_mut take".split())

def audit(source):
    text=re.sub(r'b"(?:[^"\\]|\\.)*"|//[^\n]*',lambda m:'b""' if m[0].startswith('b') else '',source)
    names=Counter(re.findall(r"^(?:pub )?(?:fn|const|record|sum|owner)\s+(\w+)",text,re.M))
    assert not [k for k,n in names.items() if n>1],names
    calls=set(re.findall(r"\b([A-Za-z_]\w*)\s*\(",text))
    extra=calls-set(names)-BUILTINS-{'and','or','if','not','while','return','in'}
    assert not extra,sorted(extra)
    assert not re.search(r"\.eq_at\s*\(|\bf32\b|\bSlice\[i64\]|\bArena\[",text)
    largest=0
    for part in re.split(r"^(?:pub )?fn ",text,flags=re.M):
        arrays=re.findall(r"(?:let|var) \w+:\s*FixedArray\[([ui]\d+),\s*(\d+)\]",part)
        size=sum(int(t[1:])//8*int(n) for t,n in arrays)
        largest=max(largest,size)
        assert size<=4096,(part.split('(')[0],size)
    return dict(symbols=len(names),max_local_array_bytes=largest,unresolved=0,duplicates=0)

if __name__=="__main__":
    print(audit("\n".join(Path(f).read_text() for f in Path("order").read_text().split())))

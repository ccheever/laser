"""Conservative checks for silent compiler hazards in the ordered join."""
import re
from collections import Counter
from pathlib import Path

BUILTINS=set("as_u32 as_u64 as_u8 as_i32 as_i64 as_slice as_mut_slice fixed_new read_u32_le read_u64_le tail tail_mut take".split())

def joined():
    parts=[]
    for name in Path("order").read_text().split():
        part=Path(name).read_text()
        if name.endswith("/number.lsrk"):
            # Only the integral API, no decimal floating point tables.
            part=part[part.index("pub fn base_integer"):part.index("// Compare numerator plus")]
        elif name.endswith("/origin.lsrk"):
            # Operation carries the parsed origin. Only scheme matching is used.
            part=part[:part.index("pub fn gr_scheme_source")]
        elif name.endswith("/process.lsrk"):
            # The grant operation list reader uses this delimiter helper.
            part=part[part.index("fn gr_after_separator"):]
        parts.append(part.expandtabs(2))
    return "\n".join(parts)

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
    print(audit(joined()))


def helper_source(path=None):
    files = [Path("oracle", name) for name in ("trace.lsrk", "edges.lsrk")]
    # Local regression suites run in the full replay and in their owner's sweep.
    files.extend(f for f in sorted(Path("oracle/regressions").glob("*.lsrk"))
                 if path is None or f.name==path.name)
    return "\n".join(f.read_text().expandtabs(2) for f in files)

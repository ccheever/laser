"""Check disjoint one-edit neighborhoods against the vendored Plan roster."""
import re
def prove(path):
    words=re.search(r'PLAN_HAPTIC_KINDS: Slice\[u8\]=b"([^"]+)"',path.read_text())[1].split()
    seen=set()
    for w in words:
        variants=set()
        for i in range(len(w)+1):
            a,b=w[:i],w[i:]
            if b:variants.add(a+b[1:])
            if len(b)>=2:variants.add(a+b[1]+b[0]+b[2:])
            for c in map(chr,range(128)):
                variants.add(a+c+b)
                if b:variants.add(a+c+b[1:])
        assert seen.isdisjoint(variants)
        seen.update(variants)
    return len(seen)

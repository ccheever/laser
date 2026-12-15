"""Reproducible upper-level comparison of the stock and adapted source files.

Count matching source lines in order (including comments and declarations)
only in the indicated host-facing regions. This is an inventory of retained
source, not a translation ratio or an estimate of algorithmic complexity.
"""
from difflib import SequenceMatcher

regions={
    'browser':[(1,107)],
    'execute':[(1,48),(63,79),(167,1000)],
    'lib':[(23,309),(415,513),(550,602)],
    'submit':[(9,33),(158,332),(362,561),(582,591)],
    'window':[(1,45),(190,234),(259,703)],
}

def retained(reference,adapted):
    result={}
    for name,spans in regions.items():
        before=(reference/(name+'.rs')).read_text().splitlines()
        after=(adapted/(name+'.rs')).read_text().splitlines()
        matches=SequenceMatcher(None,before,after,autojunk=False).get_matching_blocks()
        shared={i+1 for m in matches for i in range(m.a,m.a+m.size)}
        host={i for a,b in spans for i in range(a,b+1)}
        assert max(host)<=len(before)
        result[name+'.rs']=dict(total=len(before),regions=spans,unchanged_in_regions=len(shared & host),
            unchanged_nonblank_in_regions=sum(bool(before[i-1].strip()) for i in shared & host))
    return result

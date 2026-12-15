"""Check the audit's m9 arithmetic substitution on the shipped table."""
import ast
from pathlib import Path


def width_bounds():
    lines=Path("vendor/width/data.lsrk").read_text().splitlines()
    def value(key):
        return ast.literal_eval(next(x.split("=",1)[1] for x in lines if x.startswith("const "+key+":")))
    states=value("TERM_WIDTH_COUNT")
    table=value("TERM_WIDTH_STATES")
    assert len(table)%(2*states)==0
    edges=[(i//2%states,table[i+1],table[i]-1) for i in range(0,len(table),2)]
    # Each input consumes at least a byte. Even the largest intermediate
    # total fits u64 for every u32-length slice.
    assert max(delta for _,_,delta in edges)*0xffffffff+1<1<<64
    # A lower bound invariant across all classes, even impossible successors.
    least={0:0}
    for _ in range(states):
        for start,end,delta in edges:
            if start in least:
                cost=least[start]+delta
                least[end]=min(least.get(end,cost),cost)
    assert least[0]==0 and min(least.values())>=0
    for start,end,delta in edges:
        if start in least:
            assert least[start]+delta>=least[end]
    return dict(states=states,reachable=len(least),classes=len(edges)//states,
                zero_entries=table[::2].count(0))

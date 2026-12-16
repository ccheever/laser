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
    # A Rust str occupies at most isize::MAX bytes, even when it spans
    # loans. ASCII classes add at most two cells per byte. Other classes
    # consume at least two bytes, and no class adds more than four cells.
    changes=bytes(value("TERM_WIDTH_CHANGES"))
    ascii_groups={changes[i] for i in range(0,len(changes),4)
                  if int.from_bytes(changes[i+1:i+4],"little")<128}
    for i,(_,_,delta) in enumerate(edges):
        assert delta <= (2 if i//states in ascii_groups else 4)
    assert 2*((1<<63)-1)+1 < 1<<64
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

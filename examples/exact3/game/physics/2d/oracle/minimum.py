"""The same K program accepts both Rust minimum conventions as data."""
import json
from pathlib import Path

OPS={'capture','record_contact','update','window'}

def bind(rows,ieee):
    return [[op,args+[int(ieee)] if op in OPS else args,result] for op,args,result in rows]

def expected(rows,ieee):
    # Committed ARM results are keyed by the exact input. No result from
    # the running implementation participates in selecting the answer.
    table=Path('oracle/minimum.jsonl')
    differences={(op,tuple(args)):result for op,args,result in map(json.loads,table.read_text().splitlines())}
    seen=set()
    base=[]
    other=[]
    for op,args,result in rows:
        key=(op,tuple(args)) if op in OPS else None
        if key in differences:
            alt=differences[key]
            assert len(alt)==len(result) and alt!=result
            assert all(a==b or (a==0 and b==0x80000000) for a,b in zip(result,alt))
            seen.add(key)
            if ieee:result,alt=alt,result
            other.append([op,args,alt])
        elif op=='capture' and args[0] in (0,0x80000000) and args[5] in (0,0x80000000):
            # Exercise equal-sign ties and the reverse order in both modes.
            other.append([op,args,result])
        base.append([op,args,result])
    assert seen and seen==differences.keys()
    return bind(base,ieee),bind(other,not ieee)

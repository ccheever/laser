"""Deterministic record declarations shared as inputs, never expected bytes."""
from random import Random
def generate():
    rng=Random(0x91bda)
    tables={}
    src=["fn generated(seed:&mut u64)->usize {let mut count=0;"]
    for i in range(6):
        name=f"Row{i}"
        table=tables[name]=[(0,15)]
        fields=[]
        values=[]
        for j in range(1+i):
            k=rng.randrange(5)
            ty=["bool","u8","u16","u32","u64"][k]
            value=str(bool(rng.getrandbits(1))).lower() if not k else str(rng.getrandbits(4<<k))
            tag=10*j+rng.randrange(9)
            explicit=rng.randrange(2)
            attr=f"#[data(tag={tag})]" if explicit else ""
            table.append((0,k,tag,explicit))
            fields.append(attr+ty)
            values.append(value)
        src.append(f"#[derive(Clone,Copy,Data)] struct {name}({','.join(fields)});")
        src.append(f"count+=cases(&[{name}({','.join(values)})],&[],seed,5);")
    return tables,"\n".join(src+["count}"])

"""Generate bounded Pilot batches. Keep every operation for direct ABI playback."""
import struct
from collections import defaultdict


def tables(data):
    pos=0
    while pos<len(data):
        n=struct.unpack_from("<I",data,pos)[0]
        pos+=4
        yield data[pos:pos+n*40]
        pos+=n*40
    assert pos==len(data)


def loans(table):
    # At most one allocation for each (page, size class) can be live.
    # Include the extra block required while replacing a slot array.
    orders=defaultdict(set)
    for op,lo,hi,*_ in struct.iter_unpack("<IQQ5I",table):
        if op in (20,21,22):
            orders[hi,lo>>8].add((lo&255).bit_length())
    count=len(orders)
    pool=1+256*((count+255)//256)+sum(1<<n for ranks in orders.values() for n in ranks)
    return 81+8*count,pool+256


def tests(data, limit=1536):
    full=partial=total=replayed=0
    groups=[]
    batch=[]
    size=0
    for table in tables(data):
        n=len(table)//40
        total+=n
        piece=table[:limit*40]
        # Pure tails of identical no-result pops after the same table's
        # prefix. The unused write handle is the only changing column.
        pops=table[::40].count(26)
        if n>limit and pops>=n-limit and table[::40].endswith(bytes([26])*pops):
            first=n-pops
            tail=table[40*first:]
            assert all(row==(26,0,0,j+first+1,0,0,0,0)
                       for j,row in enumerate(struct.iter_unpack("<IQQ5I",tail)))
            piece=table[:40*first]+struct.pack("<II32x",36,pops)
            full+=1
            replayed+=pops-1
            if batch:
                groups.append(batch)
                batch=[]
                size=0
            groups.append([piece])
            replayed+=first+1
            continue
        if n>limit:
            partial+=1
        else:
            full+=1
        replayed+=len(piece)//40
        if batch and size+len(piece)>limit*40:
            groups.append(batch)
            batch=[]
            size=0
        batch.append(piece)
        size+=len(piece)
    if batch:
        groups.append(batch)
    generated=[]
    for i,group in enumerate(groups):
        # Operation 35 discards a completed independent owner.
        raw=struct.pack("<I36x",35).join(group)
        literal="".join(f"\\x{b:02x}" for b in raw)
        meta,pool=map(max,zip(*(loans(piece) for piece in group)))
        generated.append(f'fn test_la_directory_{i}() -> u32:\n\tfacets no_gc, fuel\n\tvar m: FixedArray[u64, {meta}]=fixed_new()\n\tvar slots: FixedArray[u64, {pool}]=fixed_new()\n\treturn la_pages_replay(edit meta: m.as_mut_slice(), edit pool: slots.as_mut_slice(), data: b"{literal}")\n')
    info={"tables":full+partial,"operations":total,"three_arm_operations":replayed,
          "three_arm_complete_tables":full,"three_arm_prefixes":partial,
          "prefix_limit":limit,"three_arm_batches":len(groups)}
    print("directory",info,flush=True)
    return "\n".join(generated),info

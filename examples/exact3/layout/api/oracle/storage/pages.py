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


def read_runs(table):
    # A get or get_mut never consumes the input value column. Put the
    # run length there only if every other word in the request agrees.
    encoded=bytearray()
    last=None
    for op,lo,hi,value,present,answer,made,length in struct.iter_unpack("<IQQ5I",table):
        key=op,lo,hi,present,answer,made,length
        if op in (24,25) and key==last:
            count+=1
            struct.pack_into("<I",encoded,len(encoded)-40,op+13)
            struct.pack_into("<I",encoded,len(encoded)-20,count)
        else:
            count=1
            encoded.extend(struct.pack("<IQQ5I",op,lo,hi,value,present,answer,made,length))
        last=key
    return bytes(encoded)


def restart_reads(table, limit):
    # find and find_mut return handles and take immutable K loans. At
    # a boundary reproduce every insert and removal, including misses,
    # with the original keys, payload tokens, answers and lengths.
    ops=table[::40]
    if set(ops)-{22,23,24,25,27,28} or ops.count(22)+ops.count(23)>=limit:
        return []
    prefix=bytearray()
    batches=[]
    start=0
    while start<len(table):
        end=min(len(table),start+limit*40-len(prefix))
        batches.append(bytes(prefix)+table[start:end])
        for offset in range(start,end,40):
            if table[offset] in (22,23):
                prefix.extend(table[offset:offset+40])
        start=end
    return batches


def tests(data, limit=1536, standalone=12000):
    full=partial=total=replayed=restarts=setup=0
    groups=[]
    batch=[]
    size=0
    prefixes={}
    for owner,table in enumerate(tables(data)):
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
        if limit<n<=20000 and set(table[::40])<={22,23,24,25}:
            packed=read_runs(table)
            if len(packed)<=limit*40:
                if batch:
                    groups.append(batch)
                    batch=[]
                    size=0
                groups.append([packed])
                full+=1
                replayed+=n
                continue
        # A longer owner gets its own test and fuel allowance. Keep
        # unrelated owners in small batches to limit Pilot slice copies.
        if limit<n<=standalone:
            if batch:
                groups.append(batch)
                batch=[]
                size=0
            groups.append([table])
            full+=1
            replayed+=n
            continue
        if n>standalone:
            parts=restart_reads(table,standalone)
            if parts:
                if batch:
                    groups.append(batch)
                    batch=[]
                    size=0
                groups.extend([part] for part in parts)
                setup+=sum(len(part)//40 for part in parts)-n
                restarts+=len(parts)-1
                full+=1
                replayed+=n
                continue
        if n>limit:
            partial+=1
            prefixes[owner]=len(piece)//40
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
          "read_restarts":restarts,"setup_operations":setup,
          "prefix_operations":prefixes,"prefix_limit":limit,"standalone_limit":standalone,"three_arm_batches":len(groups)}
    print("directory",info,flush=True)
    return "\n".join(generated),info

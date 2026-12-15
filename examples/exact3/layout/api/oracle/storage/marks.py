"""Restart long Pilot batches from their exact ordered unique insertions."""
import struct


def blocks(blob):
    offset=0
    while offset<len(blob):
        n=struct.unpack_from("<I",blob,offset)[0]
        offset+=4
        yield blob[offset:offset+20*n]
        offset+=20*n
    assert offset==len(blob)


def tests(blob):
    # A duplicate insert or a query never changes the Patricia tree. At
    # block boundaries replay the first insert of each key since last clear.
    chunk=[]
    prefix=[]
    groups=[]
    count=0
    for data in blocks(blob):
        for row in struct.iter_unpack("<5I",data):
            if count and count%2048==0:
                groups.append(chunk)
                chunk=prefix.copy()
            op,_,_,fresh,_=row
            chunk.append(row)
            count+=1
            if op==10 and fresh:
                prefix.append(row)
            if op in (14,15):
                prefix.clear()
        if chunk and chunk[-1][0] not in (14,15):
            chunk.append((14,0,0,0,0))
        prefix.clear()
    if chunk:
        groups.append(chunk)
    generated=[]
    for i,group in enumerate(groups):
        raw=b"".join(struct.pack("<5I",*row) for row in group)
        literal="".join(f"\\x{b:02x}" for b in raw)
        words=set()
        cap=2
        for op,index,generation,_,_ in group:
            if op in (14,15):
                words.clear()
            if op==10:
                words.add((index>>6,generation))
                cap=max(cap,2+6*len(words))
        generated.append(f'fn test_la_marks_{i}() -> u32:\n\tfacets no_gc, fuel\n\tvar buf: FixedArray[u64, {cap}]=fixed_new()\n\treturn la_mark_replay(edit buf: buf.as_mut_slice(), data: b"{literal}")\n')
    print("mark operations",count,"batches",len(generated),flush=True)
    return "\n".join(generated),count

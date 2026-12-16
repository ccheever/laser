from pathlib import Path
def owner_source():
    return Path("size_types.lsrk").read_text()+"\n"+Path("sizes.lsrk").read_text().split("\n",1)[1]

def cases():
    body=Path("oracle/size_replay.lsrk").read_text()
    def add(name, rows):
        nonlocal body
        body+=f'\npub fn test_cl_size_{name}() -> bool:\n\tfacets fuel, no_gc\n\tvar t: ClSizes=ClSizes()\n'
        for op,txn,slot,gen,node,kind,present,w,h,want in rows:
            body+=f'\tif t.step(op: {op}, txn: {str(bool(txn)).lower()}, slot: {slot}, gen: {gen}, node: {node}, kind: {kind}, present: {str(bool(present)).lower()}, w: {w}, h: {h})!={want}: return false\n'
        body+='\treturn true\n'
    add("kinds",[(1,0,i,1,1,i,1,1,1,4 if i in (2,5,12,14,23,26) else 1) for i in range(35)])
    for col in range(2):
        edges=[0,0x80000000,0x7f800000,0xff800000,0x7fc00001,0xbf800000,1,0x7f7fffff,0x3f800000]
        add("edge"+str(col),[(1,1,i,0,1,2,1,x if col else 1,1 if col else x,4 if 0<x<0x7f800000 else 2) for i,x in enumerate(edges)])
    rows=[]
    def put(slot,gen,node=1,kind=12,w=1,h=1,want=4,txn=1):
        rows.append((1,txn,slot,gen,node,kind,w!=0,w,h,want))
    def read(op,want,slot=0,gen=0):
        rows.append((op,0,slot,gen,0,0,0,0,0,want))
    def state(count,kept=0):
        read(5,(kept<<32)|count)
    put(1,0,node=0,want=0)
    put(1,0,node=3,want=3)
    put(1,0,w=0,want=0)
    state(0)
    for i in [8,5,3,7,1,4,6,2,0]:
        put(i,2,w=i+1,h=21-i,txn=0)
    state(9)
    for i in range(9):
        read(6,(i<<32)|2,i)
        read(0,((i+1)<<32)|(21-i),i,2)
    read(6,0,9)
    put(3,2,w=4,h=18,want=0)
    read(2,0,3,3)
    state(9)
    put(3,2,node=2,want=5)
    state(9,1)
    put(3,1,node=2,kind=26,want=6)
    put(3,3)
    put(3,2,w=0)
    read(2,6,0,2)
    read(2,6,8,2)
    state(8,1)
    read(0,0,3,2)
    read(0,(1<<32)|1,3,1)
    read(0,(1<<32)|1,3,3)
    read(4,0)
    state(9)
    for i in range(9):
        read(0,((i+1)<<32)|(21-i),i,2)
    put(3,2,w=22,h=26)
    read(3,0)
    read(4,0)
    read(0,(22<<32)|26,3,2)
    state(9)
    read(7,7)
    add("history",rows)
    return body

import struct
from collections import defaultdict
from pathlib import Path

ops="viewport float inset row selected constant masks id unread lookup lower named".split()

def literal(b):
    return 'b"'+''.join(f'\\x{x:02x}' for x in b)+'"'

def tests(data):
    code=Path("oracle/replay.lsrk").read_text()
    groups=defaultdict(list)
    for line in data.splitlines():
        op,key,*args=line.split("\t")
        vals=list(map(int,args))
        key=key.encode()
        if op=="name":
            groups[f"name{vals[0]}"].append(struct.pack("<II",*vals[1:]))
        else:
            groups[op].append(bytes([ops.index(op),len(key),len(vals)])+struct.pack("<%dI"%len(vals),*vals)+key)
    for group,rows in groups.items():
        limit={"lookup":50,"named":32}.get(group,350)
        for i in range(0,len(rows),limit):
            code+=f"\n@export_abi\npub fn test_cp_catalogue_{group}_{i}() -> u32:\n\tfacets no_gc, fuel\n"
            b=literal(b''.join(rows[i:i+limit]))
            if group.startswith("name") and group[-1].isdigit():
                code+=f"\treturn cp_catalogue_names(g: {group[-1]},data: {b})\n"
            else:
                code+=f"\treturn cp_catalogue_batch({b})\n"
    return code

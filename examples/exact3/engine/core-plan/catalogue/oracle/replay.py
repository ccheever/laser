import struct, fixtures
from collections import defaultdict
from pathlib import Path

ops="viewport float inset row selected constant masks id unread lookup lower named links surface fetch timer header module target feature property".split()

def literal(b):
    return 'b"'+''.join(f'\\x{x:02x}' for x in b)+'"'

def tests(data):
    code=Path("oracle/replay.lsrk").read_text()+Path("oracle/admission_tests.lsrk").read_text()
    groups=defaultdict(list)
    extra=[]
    errors=[]
    for line in data.splitlines():
        op,key,*args=line.split("\t")
        if op=="json_error":
            errors.append((key,*args))
            continue
        if op=="refusal":
            extra.append(fixtures.refused(key,len(extra),literal))
            continue
        if op=="schema":
            extra.append(fixtures.replay(key,len(extra),literal))
            continue
        vals=list(map(int,args))
        key=key.encode()
        if op=="source_rows":
            pool=literal(key)
            code+="\n@export_abi\npub fn test_cp_catalogue_sources() -> u32:\n"
            code+=f"\tvar rows: FixedArray[u32,{len(vals)}]=fixed_new()\n"
            code+=f"\tvar kinds: FixedArray[u8,{len(vals)//5}]=fixed_new()\n"
            for i,v in enumerate(vals):
                code+=f"\trows[{i}]={v}\n"
            code+=f"\tif cp_sources_new(text: {pool},rows: rows.as_slice(),edit kinds: kinds.as_mut_slice())!=0: return 1\n"
            continue
        if op=="source":
            code+=f"\tif cp_sources_kind(text: {pool},rows: rows.as_slice(),kinds: kinds.as_slice(),source: {literal(key)})!={vals[0]}: return 2\n"
            continue
        if op=="name":
            groups[f"name{vals[0]}"].append(struct.pack("<II",*vals[1:]))
        else:
            groups[op].append(bytes([ops.index(op),len(key),len(vals)])+struct.pack("<%dI"%len(vals),*vals)+key)
    code+="\treturn 0\n"
    for group,rows in groups.items():
        limit={"target":8,"lookup":50,"named":32,"links":100}.get(group,350)
        for i in range(0,len(rows),limit):
            code+=f"\n@export_abi\npub fn test_cp_catalogue_{group}_{i}() -> u32:\n\tfacets no_gc, fuel\n"
            b=literal(b''.join(rows[i:i+limit]))
            if group.startswith("name") and group[-1].isdigit():
                code+=f"\treturn cp_catalogue_names(g: {group[-1]},data: {b})\n"
            else:
                code+=f"\treturn cp_catalogue_batch({b})\n"
    return code+"".join(extra)+fixtures.json_errors(errors,literal)

"""Pack rows emitted by K into the runtime ABI. No Exact3 sources needed."""
import ast
import os
import struct
from collections import defaultdict
from pathlib import Path
from rules import literal


def regenerate(program,run):
    # The cache includes the union of native, scene and image entries.
    output=run(2,program,"11",env=dict(os.environ, CP_EMIT_ADMISSION="1"))
    compiled=defaultdict(list)
    for line in output.splitlines():
        group,key,value,aux=line.split("\t")
        compiled[int(group)].append((key.encode(),int(value),int(aux)))
    source=Path("schema.lsrk").read_text()
    def read(name):
        return ast.literal_eval(source.split("CP_CATALOGUE_"+name+": Slice[u8]=")[1].splitlines()[0])
    groups=struct.unpack("<17H",read("GROUPS"))
    descriptors=read("DESCRIPTORS")
    text=read("TEXT")
    def stable(group):
        # The independent catalogue, schema and vocabulary inputs survive.
        for i in range(groups[group],groups[group+1]):
            offset,size,value=struct.unpack_from("<HBxI",descriptors,i*8)
            yield text[offset:offset+size],value,0
    ends=[0]
    pool=bytearray()
    packed=bytearray()
    index=[65535]*1024
    for g in range(16):
        entries=compiled[g] if 6<=g<=10 else list(stable(g))
        if g==15:
            entries[:3]=[(key,0,0) for key,_,_ in compiled[21]]
        for i,(key,value,slot) in enumerate(entries):
            packed.extend(struct.pack("<HBxI",len(pool),len(key),value))
            pool.extend(key+b"|")
            if g==6:
                assert index[slot]==65535
                index[slot]=i
        ends.append(len(packed)//8)
    def dense(group):
        data=bytearray([255])*(1+max(v for _,v,_ in stable(1)))
        for _,id,value in compiled[group]:
            assert data[id]==255
            data[id]=value
        return data
    values=dict(GROUPS=struct.pack("<17H",*ends),TEXT=pool,DESCRIPTORS=packed,
                CARRIED=dense(19),READERS=dense(20),INDEX=struct.pack("<1024H",*index),
                STDLIB=read("STDLIB"))
    return source.split("const CP_CATALOGUE_GROUPS:")[0]+"".join(
        f"const CP_CATALOGUE_{k}: Slice[u8]={literal(v)}\n" for k,v in values.items())

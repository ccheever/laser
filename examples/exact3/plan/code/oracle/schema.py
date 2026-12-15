"""Transport the ordered schema fields until the schema group's loader joins."""
import json,struct

def projection(path):
    schema=json.loads(path.read_bytes())
    def string(s):
        return bytes([len(s)])+s.encode()
    buf=bytearray([len(schema["tables"])])
    for t in schema["tables"]:
        buf+=string(t["name"])
    enums={**dict(sorted(schema["enums"].items())),"Stdlib":schema["stdlib"]}
    buf.append(len(enums))
    for k,v in enums.items():
        buf+=string(k)+struct.pack("<H",len(v))
    buf.append(len(schema["opcodes"]))
    for op in schema["opcodes"]:
        buf.extend([op.get("format_extension")=="resource_pages",len(op["operands"])])
        for operand in op["operands"]:
            buf+=string(operand)
    return buf

def count_vectors(name,data):
    # Count complete records, independent of K test batching.
    if name in {"layout","flags","ops","paged"}:
        return len(data)//{"layout":14,"flags":1,"ops":2,"paged":33}[name]
    if name in {"schema","forward","sugar"}:
        return 1
    p=0
    def word():
        nonlocal p
        v=struct.unpack_from("<I",data,p)[0]
        p+=4
        return v
    def skip(units=1):
        nonlocal p
        n=word()
        p+=n*units
    if name=="cuts":
        skip(4)
        skip(4)
        return (len(data)-p)//12
    if name=="checks":
        p=244
    count=0
    while p<len(data):
        if name=="nums":
            p+=8
            skip()
            skip()
        elif name=="emit":
            p+=2+9*data[p+1]
            p+=1+data[p]
        elif name in ("checks","steps"):
            n=word()
            p+=n+8
            if name=="steps":
                p+=1 if data[p]==255 else 33
            else:
                p+=16
        else:
            skip(4)
            skip()
            if name=="orders":
                p+=12
            elif name=="walks":
                skip()
                p+=4
                for i in range(word()):
                    p+=4
                    if word()!=255:
                        p+=32
            elif name=="reads":
                skip()
                skip(4)
                skip(4)
                skip()
                p+=8
                skip(4)
                if word()!=0xffffffff:
                    skip()
            elif name=="keys":
                for i in range(3):
                    skip(4)
                p+=9
                if data[p-1]==0:
                    skip()
            elif name=="views":
                for i in range(4):
                    skip(4)
                for i in range(2):
                    if word()!=0xffffffff:
                        p+=12
            else:
                raise ValueError(name)
        count+=1
    assert p==len(data)
    return count

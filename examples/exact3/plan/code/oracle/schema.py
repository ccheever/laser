"""Transport the ordered schema fields until the schema group's loader joins."""
import json,struct

def projection(path):
    schema=json.loads(path.read_bytes())
    def string(s):
        return bytes([len(s)])+s.encode()
    buf=bytearray([len(schema["tables"])])
    for t in schema["tables"]:
        buf+=string(t["name"])
    enums={**schema["enums"],"Stdlib":schema["stdlib"]}
    buf.append(len(enums))
    for k,v in sorted(enums.items()):
        buf+=string(k)+struct.pack("<H",len(v))
    buf.append(len(schema["opcodes"]))
    for op in schema["opcodes"]:
        buf.extend([op.get("format_extension")=="resource_pages",len(op["operands"])])
        for operand in op["operands"]:
            buf+=string(operand)
    return buf

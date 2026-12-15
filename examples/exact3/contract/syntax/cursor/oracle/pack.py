from pathlib import Path
import struct
data=Path("trees.bin").read_bytes()
offset=count=batch=0
with open("trees.lsrk","w") as out:
    while offset<len(data):
        start=offset
        while offset<len(data) and offset-start<5500:
            size=struct.unpack_from("<I",data,offset)[0]
            offset+=size+4
            count+=1
        text=''.join('\\x%02x'%i for i in data[start:offset])
        out.write(f'const CS_TREES_{batch}: Slice[u8]=b"{text}"\n')
        out.write(f'pub fn test_cs_green_{batch}() -> bool:\n  return cs_verify_trees(CS_TREES_{batch})\n')
        batch+=1
assert offset==len(data)
print(count,"trees",batch,"batches")
with open("repairs.lsrk","w") as out:
    for label in ("methods","digits","hints","blocks","errors","uses","names","expected","dups"):
        data=Path(f"{label}.bin").read_bytes()
        text=''.join('\\x%02x'%i for i in data)
        out.write(f'const CS_CURSOR_{label.upper()}: Slice[u8]=b"{text}"\n')
        out.write(f'pub fn test_cs_{label}() -> bool:\n  return cs_verify_{label}(CS_CURSOR_{label.upper()})\n')

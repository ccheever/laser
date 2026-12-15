"""Embed the just harvested answers in the test join, never the library."""
import struct
from pathlib import Path

def literal(name, buf):
    escaped = "".join(map("\\x{:02x}".format, buf))
    print(f'const CORE_VEC_{name.upper()}: Slice[u8]=b"{escaped}"')

for name in ["held","action","release","debug","columns","pages","slots","slot_images","exhaustion"]:
    literal(name,Path(name+".bin").read_bytes())
literal("bounds",b"".join(struct.pack("<9I",*map(int,s.split())) for s in Path("bounds.txt").read_text().splitlines()))
# Pack common 64-bit trace words into 16 bits, escaping everything else.
buf = bytearray()
steps = group = total = 0
with open("traces.bin","rb") as f:
    while head:=f.read(8):
        n,m = struct.unpack("<II",head)
        assert n <= 388 and m <= 32768
        steps += (n - 4) // 6
        buf.extend(head)
        buf.extend(f.read(4*n))
        for (x,) in struct.iter_unpack("<Q",f.read(8*m)):
            row,col=divmod(x,1<<32)
            if x<32768:
                buf.extend(struct.pack("<H",x))
            elif row<64 and col<64:
                buf.extend(struct.pack("<H",32768+row*64+col))
            else:
                buf.extend(struct.pack("<HQ",65535,x))
        if steps >= 128:
            literal(f"traces_{group}",buf)
            print(f"fn test_core_traces_{group}() -> bool:\n\tfacets no_gc, fuel\n\treturn core_replay_traces(data: CORE_VEC_TRACES_{group}, expected: {steps})")
            total += steps
            group += 1
            buf.clear()
            steps=0
assert not buf and total==4109

"""Lossless framing of test inputs. Stream comparisons also run without folding."""
from pathlib import Path
import struct

oracle = Path(__file__).resolve().parent
syntax = oracle.parents[1]


def streams():
    data = Path("cases.bin").read_bytes()
    pos = 0
    while pos < len(data):
        size,line,col,sid,n,t,e,b = struct.unpack_from("<8I",data,pos)
        base = pos+32+size
        words = 5*n+10*t+7*e
        end = base+4*words
        h = 14695981039346656037
        for (v,) in struct.iter_unpack("<I",memoryview(data)[base:end]):
            h = ((h ^ v)*1099511628211) & 0xffffffffffffffff
        for v in data[end:end+b]:
            h = ((h ^ v)*1099511628211) & 0xffffffffffffffff
        # Refused scans still build a private recovering prefix.
        yield (n, t if not e else 4*n+3, size+b, data[pos:pos+32]+struct.pack("<Q",h)+data[pos+32:base])
        pos = end+b
    assert pos == len(data)


def literal(data):
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else '\\x%02x'%b for b in data)+'"'


def generate():
    batches = []
    buf = bytearray()
    nr = nt = nb = 0
    count = 0
    for n,t,b,packet in sorted(streams()):
        if buf and len(buf)+len(packet)>48000:
            batches.append((buf,nr,nt,nb))
            buf = bytearray()
            nr = nt = nb = 0
        buf.extend(packet)
        count += 1
        nr,nt,nb = max(nr,n),max(nt,t),max(nb,b)
    if buf:
        batches.append((buf,nr,nt,nb))
    with open("streams.lsrk","w") as f:
        f.write(Path("syntax.lsrk").read_text())
        f.write((oracle/"stream.lsrk").read_text())
        for j,(data,raw,tok,text) in enumerate(batches):
            f.write(f'''const CS_CASES_{j}: Slice[u8]={literal(data)}
pub fn test_cs_cases_inputs_{j}() -> u32:
  var raw: FixedArray[u32, {max(1,raw*5)}]=fixed_new()
  var tokens: FixedArray[u32, {max(11,11*tok)}]=fixed_new()
  var errors: FixedArray[u32, 140]=fixed_new()
  var stack: FixedArray[u32, {max(1024,raw+1)}]=fixed_new()
  var text: FixedArray[u8, {max(1,text)}]=fixed_new()
  return cs_cases_stream(data: CS_CASES_{j}, edit raw: raw.as_mut_slice(), edit tokens: tokens.as_mut_slice(), edit errors: errors.as_mut_slice(), edit stack: stack.as_mut_slice(), edit text: text.as_mut_slice())
''')
    print(count,"streams",len(batches),"batches",max(x[1] for x in batches),"raw rows")
    return count


if __name__ == "__main__":
    generate()

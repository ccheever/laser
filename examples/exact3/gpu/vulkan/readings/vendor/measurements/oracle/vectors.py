import struct, lzma
from pathlib import Path
def unpack(data):
    at=0
    while at<len(data):
        row=[]
        for _ in range(10):
            n=struct.unpack_from("<I",data,at)[0]
            at+=4
            row.append(data[at:at+n])
            at+=n
        yield row
    assert at==len(data)
def literal(data):
    return 'b"'+''.join(chr(x) if 32<=x<=126 and x not in (34,92) else f'\\x{x:02x}' for x in data)+'"'
def cases(rows):
    for i,row in enumerate(rows):
        yield f'pub fn test_record_{i}() -> bool:\n\tlet s={literal(row[0])}\n\treturn gm_replay_frames(s:, expected: {literal(b"".join(row[1:7]))})\n'
if __name__=="__main__":
    import sys
    print(''.join(cases(list(unpack(lzma.decompress(Path("oracle/records.xz").read_bytes())))[int(sys.argv[1]):int(sys.argv[2])])))

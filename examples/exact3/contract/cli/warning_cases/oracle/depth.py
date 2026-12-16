"""Lossless space runs for large and deeply indented fixtures."""
from pathlib import Path
import struct,re
def pack(frame,literal,index):
    size,line,col,_,rows,_,_,_=struct.unpack_from('<8I',frame)
    data=frame[32:32+size]
    assert b'\x00' not in data and line==col==1
    encoded=re.sub(b' {8,}',lambda m:b'\x00'+struct.pack('<I',m.end()-m.start()),data)
    expected=bytearray()
    last=0
    for i in range(rows):
        kind,a,b,x,y=struct.unpack_from('<5I',frame,32+size+i*20)
        assert a==last and line==x and col==y
        expected.extend(struct.pack('<II',kind,b-a))
        if data[a:b]==b'\n':line+=1;col=1
        else:col+=b-a
        last=b
    assert last==size
    return (f'pub fn test_cli_indented_{index}() -> bool:\n'
            f'  return cli_depth_stream(data: {literal(encoded)},expected: {literal(expected)},size: {size},templates: {str(96 in data).lower()})\n')

import struct

def literal(data):
    return ''.join(rf'\x{x:02x}' for x in data)

def child_tests(out):
    data=(out/'children').read_bytes()
    drain=literal((out/'drain').read_bytes())
    source=[f'pub fn test_la_lists_child_drain() -> u32:\n\tfacets fuel\n\treturn la_lists_drain_trace(b"{drain}")\n']
    for i in range(0,len(data),104):
        row=data[i:i+104]
        n=struct.unpack_from('<Q',row)[0]
        source.append(f'pub fn test_la_lists_child_{n}() -> u32:\n\tfacets fuel\n\treturn la_lists_child_case(b"{literal(row)}")\n')
    data=(out/'groups').read_bytes()
    start=at=0
    values=0
    while at<len(data):
        n=struct.unpack_from('<I',data,at)[0]
        assert 0<n<=65
        values+=n
        at+=12*n+12
        if at-start>=5000 or at==len(data):
            source.append(f'pub fn test_la_lists_placed_{start}() -> u32:\n\tfacets fuel\n\treturn la_lists_placed_cases(b"{literal(data[start:at])}")\n')
            start=at
    assert at==len(data)
    return '\n'.join(source),values

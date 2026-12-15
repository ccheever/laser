"""Encode deterministic sets of ABI loans captured during a checked comparison."""
import json
from pathlib import Path

def encode(line):
    tag,args,fields,before,after,ret=json.loads(line)
    assert len(after)==len(before)<=96
    def words(values):
        return b''.join(bytes([n]) if n<255 else b'\xff'+n.to_bytes(8,'little') for n in values)
    sizes=list(map(len,fields))
    return (bytes([tag,len(before)])+words(args+[0]*(4-len(args))+sizes+[0]*(4-len(sizes))+[ret])
            +words(before)+words(after)+b''.join(map(bytes,fields)))

def literal(data):
    return 'b"'+''.join(f'\\x{c:02x}' for c in data)+'"'

def pack(trace, label):
    rows=sorted(set(map(encode,Path(trace).read_text().splitlines())))
    assert rows
    result=''
    for i in range(0,len(rows),16):
        result+=f'pub fn test_{label}_{i}() -> bool:\n\treturn studio_replay({literal(b"".join(rows[i:i+16]))})\n'
    return result,len(rows)

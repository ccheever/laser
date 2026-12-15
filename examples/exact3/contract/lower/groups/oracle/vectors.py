import struct,collections
from pathlib import Path
here=Path(__file__).parent
def replay(rows):
    cases=collections.defaultdict(list)
    for line in rows.splitlines():
        op,x,answer,data=line.split(' ')
        x=bytes.fromhex(x)
        data=bytes.fromhex(data) if data!="-" else b""
        assert len(data)<=4096
        cases[op].append(struct.pack('<BIII',int(op),len(x),int(answer),len(data))+x+data)
    code=(here/'replay.lsrk').read_text()
    def test(op,i,b):
        lit=''.join('\\x%02x'%v for v in b)
        return f'\npub fn test_cl_groups_op{op}_{i}() -> bool:\n  facets no_gc, fuel\n  return cl_g_replay(b"{lit}")\n'
    for op,v in cases.items():
        data=b''
        start=0
        for i,b in enumerate(v):
            if data and len(data)+len(b)>2500:
                code+=test(op,start,data)
                start=i
                data=b''
            data+=b
        code+=test(op,start,data)
    return code,{'op'+op:len(v) for op,v in cases.items()}

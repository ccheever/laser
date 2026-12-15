"""Pair Rust answers with the state and host completion packets for replay."""
import gzip
import json
from pathlib import Path
import re

def normalize(s):
    # TempDir embeds the process ID and the host's canonical temporary path.
    return re.sub(r'/[^"\\]*?/exact-dev-preflight-escape-[0-9]+-[0-9]+/secret.contract',
                  '/tmp/exact-dev-preflight-escape/secret.contract',s)

def load(path):
    return [json.loads(normalize(line)) for line in path.read_text().splitlines()]

def compare(ref, trace):
    events=iter(trace)
    packets=[]
    for i,row in enumerate(ref):
        stream=len(row)==3
        replies=row[2].splitlines() if stream else [row[2]]
        lines=row[1].splitlines() if stream else [row[1]]
        assert len(lines)==len(replies)
        for raw,expected in zip(lines,replies):
            packet=None
            actual=next(events)
            while actual[0]=='step':
                packet,st=actual[1:3]
                actual=next(events)
            want=['stream',row[0],expected] if stream else row
            if want!=actual:
                raise AssertionError(f'vector {i} {row[0]}\nRust {str(want)[:900]}\nK {str(actual)[:900]}')
            if packet:
                assert json.loads(packet)[0]==json.loads(raw)
                packets.append([packet,st,expected or ''])
            else:
                assert stream
                packets.append([raw,None,expected])
    assert next(events,None) is None
    return packets

def save_vectors(ref,packets):
    data=json.dumps([ref,packets],separators=(',',':'),ensure_ascii=False).encode()
    Path('oracle/sessions.json.gz').write_bytes(gzip.compress(data,mtime=0))

def frozen(ref):
    answers,packets=json.loads(gzip.decompress(Path('oracle/sessions.json.gz').read_bytes()))
    assert answers==ref, 'stock answers changed'
    return packets

def literal(t):
    return 'b"'+''.join(chr(i) if 32<=i<127 and i not in (34,92)
                      else '\\x%02x'%i for i in t.encode())+'"'

def tests(packets):
    for i,(packet,st,expected) in enumerate(packets):
        fn=f'\npub fn test_mcp_{i}() -> bool:\n'
        if st is None:
            if len(packet)>65536:
                assert set(packet)=={'x'}
                fn+='\tvar line: FixedArray[u8, 65538]=fixed_new()\n'
                fn+='\tfor j in 0..<65538: line[j]=120\n'
                fn+=f'\treturn mcp_rejected(line: line.as_slice(), expected: {literal(expected)})\n'
            else:
                fn+=f'\treturn mcp_rejected(line: {literal(packet)}, expected: {literal(expected)})\n'
        else:
            fn+='\tvar st: FixedArray[u64, 12]=fixed_new()\n'
            for j,x in enumerate(st):
                if x:fn+=f'\tst[{j}]={x}\n'
            fn+=f'\treturn mcp_replay(s: {literal(packet)}, st: st.as_slice(), expected: {literal(expected)})\n'
        yield fn

"""Reconstruct the separate provider loans from the retained pair packet."""
import json
from replay import lit

def cases(oracle):
    seen=set()
    for line in (oracle/'push.jsonl').read_text().splitlines():
        for info,errors,raw,op in json.loads(line)[1]:
            if not info[6] or bytes(raw) in seen:continue
            packet=bytes(raw)
            seen.add(packet)
            tag=info[4]
            assert info[4]==info[5] and tag in (2,3)
            if tag==2:
                start=12
                split=int.from_bytes(packet[4:8],'little')
                assert packet[:4]==bytes([1,0,0,0]) and packet[8:12]==bytes(4)
            else:
                start=5
                split=start+4+int.from_bytes(packet[start:start+4],'little')
                assert packet[4]==7 and int.from_bytes(packet[:4],'little')==len(packet)-4
            assert start<split<len(packet)
            yield tag,packet[start:split],packet[split:],packet

def replay(oracle):
    parts=[(oracle/'receipt_vectors.lsrk').read_text()]
    for i,(kind,left,right,packet) in enumerate(cases(oracle)):
        parts.append(f"""pub fn test_xcli_receipt_{i}() -> bool:
	facets fuel
	return xcli_receipt_test(kind: {kind},left: {lit(left)},right: {lit(right)},expected: {lit(packet)})""")
    return '\n'.join(parts)+'\n'

def wasm(oracle,w):
    (w/'receipt.json').write_text(json.dumps(list(cases(oracle)),default=list))

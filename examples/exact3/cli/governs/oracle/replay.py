import os,json,struct
from pathlib import Path

def lit(x):
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else f'\\x{c:02x}' for c in x)+'"'

def same(a, b):
    """JSON equality with integers exact and floats bit for bit."""
    if isinstance(a, float) or isinstance(b, float):
        return isinstance(a, float) and isinstance(b, float) and struct.pack("<d", a) == struct.pack("<d", b)
    if isinstance(a, bool) or isinstance(b, bool):
        return type(a) is type(b) and a == b
    if isinstance(a, list) and isinstance(b, list):
        return len(a) == len(b) and all(map(same, a, b))
    if isinstance(a, dict) and isinstance(b, dict):
        return a.keys() == b.keys() and all(same(a[k], b[k]) for k in a)
    return type(a) is type(b) and a == b

# A transcript is K's requests and replies as the wasm run recorded them.
# Each command's final reply is checked here against Rust's answer in the
# vector (every op of an `each` trace, else the last), independently of the
# wasm runner, before it becomes the native builds' expectation. Vectors
# served from the real tree (`disk`) or that grew the loans past the base
# size (`skipped`) are not replayed: their storage exceeds what a test
# function can hold. The wasm run compares them with Rust.
def replay(rows):
    recorded=json.loads((Path(os.environ["TMPDIR"])/"traces.json").read_text())
    traces,scales=recorded["traces"],recorded["scales"]
    assert len(traces)==len(rows)==len(scales)
    skipped=[j for j,(op,x,y) in enumerate(rows) if op not in ('scan','pattern') and (scales[j]!=1 or not traces[j])]
    for j,(op,x,y) in enumerate(rows):
        if op in ('scan','pattern') or j in skipped:
            continue
        answers=[json.loads(bytes.fromhex(out)) for cmd,rc,src,tag,out in traces[j] if tag==0]
        if op=='trace' and x.get('each'):
            assert len(answers)==len(y) and all(map(same,answers,y)), j
        else:
            assert answers and same(answers[-1],y), j
    test=r"""
fn gv_replay(trace: Slice[u8]) -> bool:
	facets no_gc, fuel
	var t: FixedArray[u64,16384]=fixed_new()
	var b: FixedArray[u8,32768]=fixed_new()
	var ev: FixedArray[u32,8192]=fixed_new()
	var dst: FixedArray[u8,8192]=fixed_new()
	var i: u32=0
	while i<trace.len:
		let cmd=as_u32(trace[i])
		let rc=as_u32(trace[i+1])
		let op=as_u64(trace[i+2])
		let size=trace.read_u32_le(i+3)
		let expected=trace.read_u32_le(i+7)
		i+=11
		let tail=trace.tail(i)
		let src=tail.take(size)
		let code=gv_step(command: cmd, rc:, s: src, edit t: t.as_mut_slice(), edit b: b.as_mut_slice(), edit ev: ev.as_mut_slice(), edit dst: dst.as_mut_slice())
		if code!=((op<<32)|as_u64(expected)): return false
		i+=size
		for j in 0..<expected:
			if dst[j]!=trace[i+j]: return false
		i+=expected
	return true

pub fn test_gv_refusal() -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u32,2]=fixed_new()
	if gv_scan(s: b"LLP 0001", edit dst: dst.as_mut_slice())!=4294967295: return false
	if gv_scan(s: b"\xff", edit dst: dst.as_mut_slice())!=4294967294: return false
	var t: FixedArray[u64,64]=fixed_new()
	var b: FixedArray[u8,32]=fixed_new()
	var ev: FixedArray[u32,64]=fixed_new()
	var outbuf: FixedArray[u8,16]=fixed_new()
	let stale=gv_step(command: 0, rc: 0, s: b"", edit t: t.as_mut_slice(), edit b: b.as_mut_slice(), edit ev: ev.as_mut_slice(), edit dst: outbuf.as_mut_slice())
	return stale==18446744073709551614

"""
    cases=[(j,op,x,y) for j,(op,x,y) in enumerate(rows) if op!='scan' and j not in skipped]
    batch_size=12
    for bidx in range(0,len(cases),batch_size):
        test+=f'\npub fn test_gv_batch_{bidx//batch_size}() -> bool:\n\tfacets no_gc, fuel\n'
        for j,op,x,y in cases[bidx:bidx+batch_size]:
            if op=='pattern':
                for i,expected in enumerate(y):
                    test+=f'\tif gv_matches(a: {lit(x[0].encode())}, path: {lit(x[1].encode())}, op: {i})!={str(expected).lower()}: return false\n'
            else:
                trace=bytearray()
                for cmd,rc,src,tag,output in traces[j]:
                    src=bytes.fromhex(src)
                    output=bytes.fromhex(output)
                    trace.extend(struct.pack("<BBBII",cmd,rc,tag,len(src),len(output)))
                    trace.extend(src)
                    trace.extend(output)
                assert trace
                test+=f'\tif not gv_replay({lit(trace)}): return false\n'
        test+='\treturn true\n'
    return test,skipped

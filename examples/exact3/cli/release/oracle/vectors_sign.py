import struct,json
from replay import lit

def cases():
    def num(x): return struct.pack('<I',x)
    def text(v): return num(len(v))+v
    args=(b'--force',b'--sign',b'-',b'--entitlements')
    cmd=num(1)+text(b'/usr/bin/codesign')+num(4)+b''.join(map(text,args))+num(1)+num(0)
    yield 0,b'',cmd
    yield 1,b'',num(2)
    for raw in [b'',b'permission denied',b'exit status: 1','killed 💡'.encode(),b'x'*512]:
        for reply in (2,3):
            error=b'codesign exited with '+raw if reply==3 else raw
            yield reply,raw,num(reply+1)+text(b'stamp.signing')+text(error)

def replay():
    body=["""pub fn test_xcli_sign_modes() -> bool:
	facets fuel
	var d: FixedArray[u8,1]=fixed_new()
	if not xcli_sign_length(4294967199) or not xcli_sign_length(4294967200): return false
	if xcli_sign_length(4294967201) or xcli_sign_length(4294967295): return false
	if xcli_sign_action(reply: 4,detail: b"",edit d: d.as_mut_slice())!= -2: return false
	if xcli_sign_action(reply: 4294967295,detail: b"",edit d: d.as_mut_slice())!= -2: return false
	if xcli_sign_choice(unsigned: false,macos: true)!=1 or xcli_sign_choice(unsigned: false,macos: false)!=2: return false
	return xcli_sign_choice(unsigned: true,macos: true)==0 and xcli_sign_choice(unsigned: true,macos: false)==0

fn xcli_sign_test(reply: u32,detail,want: Slice[u8]) -> bool:
	facets fuel
	var d: FixedArray[u8,640]=fixed_new()
	for i in 0..<3:
		let dst=d.as_mut_slice().take_mut(want.len-1+i)
		let n=xcli_sign_action(reply:,detail:,edit d: dst)
		if i==0 and n!= -1: return false
		if i==0 and reply>=2 and dst.len>=25 and dst.read_u32_le(21)!=0: return false
		if i!=0 and (n!=as_i64(want.len) or not dst.eq_at(0,want)): return false
	return true"""]
    for i,(r,d,expected) in enumerate(cases()):
        body.append(f"""pub fn test_sign_action_{i}() -> bool:
	facets fuel
	return xcli_sign_test(reply: {r},detail: {lit(d)},want: {lit(expected)})""")
    return '\n'.join(body)+'\n'

def wasm(w):
    (w/'sign.json').write_text(json.dumps(list(cases()),default=list))

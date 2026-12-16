from pathlib import Path


def literal(s):
    data=bytes.fromhex(s) if s!='-' else b''
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else '\\x%02x'%x for x in data)+'"'


lines=['''from "missing.lsrk" import cli_missing

fn cli_missing_case(path: Slice[u8], mode: u32, reply, expect, key: Slice[u8]) -> bool:
	facets no_gc, fuel
	var state: FixedArray[u32, 2]=fixed_new()
	var dst: FixedArray[u8, 64]=fixed_new()
	var yes=false
	var length: u32=0
	var asked=false
	for i in 0..<4:
		let need=path.len+length+1
		let prior=state[0]
		if cli_missing(path:, parent: reply.take(length), yes:, edit state: state.as_mut_slice(), edit dst: dst.as_mut_slice().take_mut(need-1))!=-1: return false
		if state[0]!=prior: return false
		let code=cli_missing(path:, parent: reply.take(length), yes:, edit state: state.as_mut_slice(), edit dst: dst.as_mut_slice().take_mut(need))
		if code==0: return key.len==0 and asked==(expect.len!=0)
		if code==1:
			if i!=0 or state[1]!=path.len or not dst.as_slice().eq_at(0,path): return false
			yes=mode>=2
			continue
		if code==2:
			if i!=1 or state[1]!=expect.len or not dst.as_slice().eq_at(0,expect): return false
			asked=true
			length=reply.len
			yes=mode>=3
			continue
		if code==3:
			if mode<3 or i!=2 or state[1]!=reply.len or not dst.as_slice().eq_at(0,reply): return false
			yes=mode==4
			continue
		return code==4 and i==3 and key.len>0 and state[1]==key.len and dst.as_slice().eq_at(0,key)
	return false

pub fn test_cli_missing_protocol() -> bool:
	facets no_gc, fuel
	var state: FixedArray[u32, 2]=fixed_new()
	var dst: FixedArray[u8, 1]=fixed_new()
	if cli_missing(path: b"", parent: b"", yes: false, edit state: state.as_mut_slice().take_mut(1), edit dst: dst.as_mut_slice())!=-2: return false
	state[0]=4
	return cli_missing(path: b"", parent: b"", yes: false, edit state: state.as_mut_slice(), edit dst: dst.as_mut_slice())==-2
''']
for i,row in enumerate(Path('missing.tsv').read_text().splitlines()):
    path,mode,reply,expect,key=row.split('\t')
    lines.append(f'''pub fn test_cli_missing_{i}() -> bool:
	facets no_gc, fuel
	return cli_missing_case(path: {literal(path)}, mode: {mode}, reply: {literal(reply)}, expect: {literal(expect)}, key: {literal(key)})
''')
Path('missing_test.lsrk').write_text('\n'.join(lines))

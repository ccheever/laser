import json, gzip
from pathlib import Path
def read(data):
    return [json.loads(line) for line in data.decode().split('\n') if line]
def lit(buf):
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else '\\x%02x'%c for c in buf)+'"'
def tests(cases):
    for i,(label,mode,p,ok,out) in enumerate(cases):
        want=bytes([1-ok])+out.encode()
        entry={16:'module_rust',17:'typescript',18:'rust',19:'rust_json',20:'typescript_exporting',21:'emit_invalid'}.get(mode,'rust_with_options')
        flags=f'flags: {mode}, ' if mode<16 else ''
        call=f'cli_{entry}(p: input, {flags}edit dst: '
        yield f'''
pub fn test_cli_emit_{i}() -> bool:
	facets fuel
	let input={lit(p)}
	let expected={lit(want)}
	var buffer: FixedArray[u8,{len(want)}]=fixed_new()
	if {call}buffer.as_mut_slice())!=as_i64(expected.len): return false
	if not buffer.as_slice().eq_at(0,expected): return false
	return {call}buffer.as_mut_slice().take_mut({len(want)-1}))==-1
'''
if __name__=='__main__':
    import sys
    w=Path(sys.argv[1])
    cases=read((w/'emit/cases.jsonl').read_bytes())
    (w/'replay.lsrk').write_text((w/'all.lsrk').read_text()+''.join(tests([c for c in cases if c[1]<16 or c[1] in (18,19)])))

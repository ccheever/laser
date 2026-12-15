from pathlib import Path


def literal(s):
    data = bytes.fromhex(s) if s!='-' else b''
    return 'b"'+''.join(chr(i) if 32<=i<127 and i not in (34,92) else '\\x%02x'%i for i in data)+'"'


lines = ['''from "face_read.lsrk" import cli_face_value
from "values.lsrk" import cli_canonical

fn cli_read_match(s: Slice[u8], success: bool, expected: Slice[u8]) -> bool:
	facets no_gc, fuel
	var rows: FixedArray[u32, 1024]=fixed_new()
	var buf: FixedArray[u8, 320]=fixed_new()
	var dst: FixedArray[u8, 512]=fixed_new()
	var used: FixedArray[u32, 2]=fixed_new()
	var stack: FixedArray[u32, 1024]=fixed_new()
	var order: FixedArray[u32, 192]=fixed_new()
	var tmp: FixedArray[u32, 192]=fixed_new()
	let n=cli_face_value(s:, edit rows: rows.as_mut_slice(), edit buf: buf.as_mut_slice().take_mut(s.len), edit err: dst.as_mut_slice(), edit used: used.as_mut_slice())
	if n<0: return not success and n==-10-as_i64(expected.len) and dst.as_slice().eq_at(0,expected)
	if not success or n!=as_i64(used[0]): return false
	let length=cli_canonical(skip_digest: false, rows: rows.as_slice().take(used[0]), buf: buf.as_slice().take(used[1]), edit stack: stack.as_mut_slice(), edit order: order.as_mut_slice(), edit tmp: tmp.as_mut_slice(), edit dst: dst.as_mut_slice())
	return length==as_i64(expected.len) and dst.as_slice().eq_at(0,expected)

pub fn test_cli_json_bounds() -> bool:
	facets no_gc, fuel
	var rows: FixedArray[u32, 6]=fixed_new()
	var buf: FixedArray[u8, 4]=fixed_new()
	var err: FixedArray[u8, 128]=fixed_new()
	var used: FixedArray[u32, 2]=fixed_new()
	if cli_face_value(s: b"true", edit rows: rows.as_mut_slice(), edit buf: buf.as_mut_slice(), edit err: err.as_mut_slice(), edit used: used.as_mut_slice())!=6: return false
	if cli_face_value(s: b"true", edit rows: rows.as_mut_slice().take_mut(5), edit buf: buf.as_mut_slice(), edit err: err.as_mut_slice(), edit used: used.as_mut_slice())!=-1: return false
	if cli_face_value(s: b"true", edit rows: rows.as_mut_slice(), edit buf: buf.as_mut_slice().take_mut(3), edit err: err.as_mut_slice(), edit used: used.as_mut_slice())!=-1: return false
	return cli_face_value(s: b"true", edit rows: rows.as_mut_slice(), edit buf: buf.as_mut_slice(), edit err: err.as_mut_slice(), edit used: used.as_mut_slice().take_mut(1))==-2
''']
for i,line in enumerate(Path('reader.tsv').read_text().splitlines()):
    s,ok,result=line.split('\t')
    lines.extend([f'pub fn test_cli_face_read_{i}() -> bool:', '\tfacets no_gc, fuel',
                  f'\treturn cli_read_match(s: {literal(s)}, success: {"true" if ok=="1" else "false"}, expected: {literal(result)})',''])
Path('face_read_test.lsrk').write_text('\n'.join(lines)+'\n')

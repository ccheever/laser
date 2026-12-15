import json, gzip, os, shutil
from link import link
import stage

order = stage.modules + "catalog styles elements entries listing hints lookup vocab".split()

def lit(s):
    return 'b"'+''.join({34:'\\"',92:'\\\\',10:'\\n',9:'\\t',13:'\\r'}.get(b,chr(b) if 32<=b<127 else '\\x%02x'%b) for b in s.encode())+'"'

def tests(rows):
    src = ["""fn cli_v_expect(args: Slice[u8], expected: Slice[u8], errors: Slice[u8], code: u32) -> bool:
	facets fuel
	var a: Arena[u8]=arena_new(expected.len+1)
	var b: Arena[u8]=arena_new(errors.len+1)
	for i in 0..<expected.len:
		if not a.push(0): return false
	for i in 0..<errors.len:
		if not b.push(0): return false
	var info: FixedArray[u32,3]=fixed_new()
	let n=cli_vocab_run(args:, edit dst: a.as_mut_slice(), edit err: b.as_mut_slice(), edit info: info.as_mut_slice())
	if n!=as_i64(expected.len) or info[0]!=code or info[1]!=expected.len or info[2]!=errors.len: return false
	return a.as_slice().eq_at(0,expected) and b.as_slice().eq_at(0,errors)
"""]
    for i,(argv,(code,out,errors)) in enumerate(rows):
        args=lit(''.join(a+'\0' for a in argv))
        src.append(f"""pub fn test_cli_vocab_{i}() -> bool:
	facets fuel
	return cli_v_expect(args: {args}, expected: {lit(out)}, errors: {lit(errors)}, code: {code})
""")
    return '\n'.join(src)

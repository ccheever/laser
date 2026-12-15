"""Use pinned Rust vectors from the Forma group for the four linked exports."""
from stage import here
from replay import lit
import design, verify

def tests():
    body='''
fn cli_fe_design_input(s: Slice[u8], status: u32, expected: Slice[u8]) -> bool:
	var lines: FixedArray[u32, 1536]=fixed_new()
	var words: FixedArray[u32, 1201]=fixed_new()
	var tmp: FixedArray[u8, 1200]=fixed_new()
	var dst: FixedArray[u8, 1200]=fixed_new()
	let code=forma_parse(src: s, edit lines: lines.as_mut_slice(), edit words: words.as_mut_slice(), edit tmp: tmp.as_mut_slice(), edit dst: dst.as_mut_slice())
	if as_u32(code>>32)!=status or as_u32(code)!=expected.len: return false
	for i in 0..<expected.len:
		if dst[i]!=expected[i]: return false
	return true

fn cli_fe_version_input(s: Slice[u8], reverting: bool, expected: Slice[u8]) -> bool:
	var scratch: FixedArray[u32, 4096]=fixed_new()
	var text: FixedArray[u8, 8192]=fixed_new()
	var aux: FixedArray[u8, 8192]=fixed_new()
	var raw: FixedArray[u8, 8192]=fixed_new()
	var dst: FixedArray[u8, 8192]=fixed_new()
	let n=forma_history_edits(s:, revert: reverting, edit work: scratch.as_mut_slice(), edit text: text.as_mut_slice(), edit aux: aux.as_mut_slice(), edit dst: raw.as_mut_slice())
	if n>8192: return false
	if reverting:
		if forma_history_order(raw: raw.as_slice().take(n), edit dst: dst.as_mut_slice())!=expected.len: return false
		for i in 0..<expected.len:
			if dst[i]!=expected[i]: return false
	else:
		if n!=expected.len: return false
		for i in 0..<expected.len:
			if raw[i]!=expected[i]: return false
	return true
'''
    for mode in ('syntax','history'):
        for i,line in enumerate((here/('design-'+mode+'.txt')).read_text().splitlines()):
            data=bytes.fromhex(line)
            def word(at): return int.from_bytes(data[at:at+4],'little')
            if mode=='syntax':
                end=4+word(0)
                head=f'cli_fe_design_input(s: {lit(data[4:end].hex())}, status: {word(end)}'
            else:
                end=8+word(4)
                assert word(end)==0 and word(0) in (0,1)
                head=f'cli_fe_version_input(s: {lit(data[8:end].hex())}, reverting: {str(bool(word(0))).lower()}'
            assert len(data)==end+8+word(end+4)
            body+=f'pub fn test_cli_fe_provider_{mode}_{i}() -> bool:\n\treturn {head}, expected: {lit(data[end+8:].hex())})\n'
    return body

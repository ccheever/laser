from pathlib import Path
src = ['''from "effects.lsrk" import cli_sends

pub fn test_cli_effect_ordinal_loan() -> bool:
	facets no_gc, fuel
	var scan: FixedArray[u8, 96]=fixed_new()
	if cli_sends(index: 0x12345678, edit scan: scan.as_mut_slice().take_mut(95))!=-2: return false
	if scan.as_slice().read_u32_le(92)!=0: return false
	// An empty directory rejects the ordinal but receives all four bytes.
	if cli_sends(index: 0x12345678, edit scan: scan.as_mut_slice())!=-2: return false
	return scan.as_slice().read_u32_le(92)==0x12345678

fn cli_effect_case(index: u32, bytes: Slice[u8], want: i64) -> bool:
	facets no_gc, fuel
	var scan: FixedArray[u8, 320]=fixed_new()
	for i in 0..<bytes.len:
		scan[i]=bytes[i]
	if cli_sends(index:, edit scan: scan.as_mut_slice().take_mut(95))!=-2: return false
	if cli_sends(index: 3, edit scan: scan.as_mut_slice().take_mut(bytes.len))!=-2: return false
	return cli_sends(index:, edit scan: scan.as_mut_slice().take_mut(bytes.len))==want
''']
for i,line in enumerate(Path('effects.tsv').read_text().splitlines()):
    idx,raw,want=line.split('\t')
    s=''.join('\\x%02x'%n for n in bytes.fromhex(raw))
    src.append(f'pub fn test_cli_effect_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn cli_effect_case(index: {idx}, bytes: b"{s}", want: {want})\n')
Path('effects_test.lsrk').write_text('\n'.join(src))

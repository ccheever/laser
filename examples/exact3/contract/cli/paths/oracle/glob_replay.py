from pathlib import Path


def literal(s):
    return 'b"'+''.join('\\x%02x'%i for i in bytes.fromhex(s))+'"'


out = ['''from "glob.lsrk" import cli_workspace_glob

fn cli_match_glob(pattern, relative: Slice[u8], answer: i32) -> bool:
	facets no_gc, fuel
	var cells: FixedArray[u8, 24]=fixed_new()
	return cli_workspace_glob(pattern:, relative:, edit cells: cells.as_mut_slice().take_mut(relative.len+1))==answer

pub fn test_cli_glob_boundary() -> bool:
	facets no_gc, fuel
	var cells: FixedArray[u8, 3]=fixed_new()
	if cli_workspace_glob(pattern: b"*", relative: b"abc", edit cells: cells.as_mut_slice())!=-1: return false
	if cli_workspace_glob(pattern: b"\\xff", relative: b"ab", edit cells: cells.as_mut_slice())!=-2: return false
	return cli_workspace_glob(pattern: b"?", relative: b"ab", edit cells: cells.as_mut_slice())==0
''']
for i,line in enumerate(Path('glob.tsv').read_text().splitlines()):
    pat,raw,answer=line.split('\t')
    out.extend([f'pub fn test_cli_glob_{i}() -> bool:', '\tfacets no_gc, fuel',
                f'\treturn cli_match_glob(pattern: {literal(pat)}, relative: {literal(raw)}, answer: {answer})',''])
Path('glob_test.lsrk').write_text('\n'.join(out)+'\n')

"""Generate exact and short output loans from the Rust Display oracle."""
from pathlib import Path
from replay import literal


for i,line in enumerate(Path('messages.tsv').read_text().splitlines()):
    code,x,y,text,want=line.split('\t')
    n=len(want.encode())
    print(f'pub fn test_gc_saves_error_{i}() -> bool:')
    print(f'\tvar dst: FixedArray[u8, {n}]=fixed_new()')
    if int(code)>100:
        ids=text.split(',')
        print(f'\tvar ids: FixedArray[u64, {len(ids)}]=fixed_new()')
        for j,value in enumerate(ids):
            print(f'\tids[{j}]={value}')
        call='gc_saves_diagnostic(ids: ids.as_slice(), edit dst: dst.as_mut_slice()'
    else:
        call=f'gc_saves_message(code: {code}, x: {x}, y: {y}, name: {literal(text.encode())}, edit dst: dst.as_mut_slice()'
    print(f'\tif {call}.take_mut({n-1}))!=GD_NONE: return false')
    print(f'\treturn {call})=={n} and dst.as_slice().eq_at(0,{literal(want.encode())})')

print(r'''
pub fn test_gc_saves_bad_message() -> bool:
	var a: FixedArray[u8, 320]=fixed_new()
	var ids: FixedArray[u64, 5]=fixed_new()
	if gc_saves_message(code: 0, x: 0, y: 0, name: b"", edit dst: a.as_mut_slice())!=GD_NONE: return false
	if gc_saves_message(code: 1, x: 0, y: 0, name: b"\xff", edit dst: a.as_mut_slice())!=GD_NONE: return false
	if gc_saves_message(code: 2, x: 4294967296, y: 0, name: b"", edit dst: a.as_mut_slice())!=GD_NONE: return false
	if gc_saves_message(code: 6, x: 0, y: 256, name: b"", edit dst: a.as_mut_slice())!=GD_NONE: return false
	if gc_saves_message(code: 14, x: 4294967296, y: 0, name: b"", edit dst: a.as_mut_slice())!=GD_NONE: return false
	if gc_saves_message(code: 14, x: 0, y: 4294967296, name: b"", edit dst: a.as_mut_slice())!=GD_NONE: return false
	if gc_saves_message(code: 17, x: 0, y: 4294967296, name: b"", edit dst: a.as_mut_slice())!=GD_NONE: return false
	return gc_saves_diagnostic(ids: ids.as_slice(), edit dst: a.as_mut_slice())==GD_NONE
''')

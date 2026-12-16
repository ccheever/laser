"""Supply the pinned library bodies only to differential tests."""
import os
from pathlib import Path


def literal(data):
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else '\\x%02x'%b for b in data)+'"'


root = Path(os.environ['RUST_TREE'])/'contract/lib'
body = ['from "builtins.lsrk" import cli_builtin_bytes','']
for i,name in enumerate(('motion','content'),1):
    raw = (root/(name+'.contract')).read_bytes()
    n = len(raw)
    body.extend([f'''pub fn test_cli_builtin_{name}() -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u8,{n+1}]=fixed_new()
	dst[0]=255
	dst[{n}]=254
	if cli_builtin_bytes(ordinal: {i}, edit dst: dst.as_mut_slice().take_mut(0))!= -{n}: return false
	if cli_builtin_bytes(ordinal: {i}, edit dst: dst.as_mut_slice().take_mut({n-1}))!= -{n}: return false
	if dst[0]!=255: return false
	if cli_builtin_bytes(ordinal: {i}, edit dst: dst.as_mut_slice().take_mut({n}))!={n}: return false
	if dst[{n}]!=254 or not dst.as_slice().eq_at(0,{literal(raw)}): return false
	return cli_builtin_bytes(ordinal: {i}, edit dst: dst.as_mut_slice())=={n}
'''])
body.append('''pub fn test_cli_builtin_absent() -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u8,1]=fixed_new()
	dst[0]=251
	if cli_builtin_bytes(ordinal: 0, edit dst: dst.as_mut_slice())!=0: return false
	if cli_builtin_bytes(ordinal: 3, edit dst: dst.as_mut_slice())!=0: return false
	return dst[0]==251
''')
Path('builtins_test.lsrk').write_text('\n'.join(body))

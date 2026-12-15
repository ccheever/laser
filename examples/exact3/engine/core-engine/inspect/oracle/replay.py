from pathlib import Path

def literal(s):
    if isinstance(s,str):
        s=s.encode()
    return 'b"'+''.join('\\x%02x'%x for x in s)+'"'

def tests():
    text=Path("oracle/private.lsrk").read_text()
    for i,line in enumerate(Path("oracle/vectors.tsv").read_text().splitlines()):
        kind,*args=line.split('\t')
        text+=f'\n@export_abi\npub fn test_ce_inspect_{kind}_{i}() -> bool:\n'
        if kind=="place":
            file,row,col,expected=args
            size=len(expected.encode())
            text+=f"""	var dst: FixedArray[u8,{size}]=fixed_new()
	let n=ce_place_fmt(file:{literal(file)},line:{row},col:{col},edit dst:dst.as_mut_slice())
	return n=={size} and dst.as_slice().eq_at(0,{literal(expected)})
"""
        else:
            raise ValueError(kind)
    return text

from pathlib import Path
import json,shutil

def literal(b):
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in [34,92] else f'\\x{x:02x}' for x in b)+'"'

def tests():
    rows = [json.loads(s) for s in Path("oracle/substitutes.jsonl").read_text().splitlines()]
    body = []
    for i, (p,t,lines) in enumerate(rows):
        if i%12==0:
            if i: body.append("\treturn true")
            body.extend([f"pub fn test_lo_checks_sub_{i}() -> bool:", "\tvar dst: FixedArray[u32, 32]=fixed_new()"])
        body.append(f'\tif lo_checks_substitutes(file: {literal(p.encode())}, text: {literal(t.encode())}, edit lines: dst.as_mut_slice())!={len(lines)}: return false')
        for j,n in enumerate(lines):
            body.append(f'\tif dst[{j}]!={n}: return false')
    body.append("\treturn true")
    body.append(r'''pub fn test_lo_checks_sub_loan() -> bool:
	var dst: FixedArray[u32, 1]=fixed_new()
	if lo_checks_substitutes(file: b"web/", text: b"AgentClip\nAgentClip", edit lines: dst.as_mut_slice())!=2 or dst[0]!=1: return false
	if lo_checks_substitutes(file: b"web/\xff", text: b"", edit lines: dst.as_mut_slice())!=-1: return false
	return lo_checks_substitutes(file: b"web/", text: b"\xff", edit lines: dst.as_mut_slice())==-1''')
    return "\n".join(body)+"\n", len(rows)

def stage(d):
    for p in Path('vendor/base').glob("*.lsrk"):
        shutil.copy(p,d)
    source="".join(Path(name).read_text()+"\n" for name in Path("order").read_text().splitlines())
    source="".join(line for option in (True,False) for line in source.splitlines(True) if line.startswith("from ")==option)
    (d/"checks.lsrk").write_text(source)
    t,n=tests()
    from replay import extra
    part,m=extra(literal)
    t+=part
    n+=m
    (d/"replay.lsrk").write_text(source+t)
    return n


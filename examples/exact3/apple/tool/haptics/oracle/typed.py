from pathlib import Path
import json

def typed_tests(vectors,lit):
    cases=[]
    for v in vectors:
        if v[0]!="manifest": continue
        _,manifest,log,expected=v
        data=bytes.fromhex(expected)
        cells=[]
        text=bytearray()
        def put(tag,s=""):
            text.extend(s.encode())
            cells.extend((tag,len(text)))
        def visit(value):
            if isinstance(value,dict):
                put(3)
                for k,child in value.items():
                    put(5,k)
                    visit(child)
                put(4)
            elif isinstance(value,str): put(6,value)
            else: put(7)
        visit(json.loads(manifest))
        setup="".join(f"\tcells[{i}]={x}\n" for i,x in enumerate(cells))
        cases.append(f"""
pub fn test_haptics_typed_{len(cases)}() -> bool:
	facets no_gc, fuel
	var cells: FixedArray[u32,{len(cells)}]=fixed_new()
{setup}	var dst: FixedArray[u8,{len(data)}]=fixed_new()
	let n=at_haptics_for_value(cells: cells.as_slice(), text: {lit(bytes(text))}, log: {lit(bytes.fromhex(log))}, edit dst: dst.as_mut_slice())
	return n=={len(data)} and dst.as_slice().eq_at(0,{lit(data)})
""")
    return "".join(cases)+"\n"+Path("oracle/value_checks.lsrk").read_text()

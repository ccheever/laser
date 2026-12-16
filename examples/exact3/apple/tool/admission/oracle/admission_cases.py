from pathlib import Path
import json

def vectors(log,kind):
    return [json.loads(x.split(kind+' ',1)[1]) for x in log.splitlines() if kind+' ' in x]

def recorded(kind):
    return [json.loads(x) for x in Path("oracle/"+kind.lower()+".jsonl").read_text().splitlines()]

def cases(lit):
    pieces=[]
    for i,(name,op,a,b,p,log,expected,presentation) in enumerate(recorded("ADMISSION")):
        p,log,expected=map(bytes.fromhex,(p,log,expected))
        n=int.from_bytes(p[:4],"little")
        a,b=str(a).lower(),str(b).lower()
        code=f"""
pub fn test_{op}_{i}() -> bool:
	facets fuel
	var dst: FixedArray[u8, {max(1,len(expected))}]=fixed_new()
"""
        if op!="product":
            code+=f"\tif at_admission_presentation(p: {lit(p)})!={str(presentation).lower()}: return false\n"
        if op=="product":
            call=f"at_product_refusals(log: {lit(log)}, canvas: {a}, world: {b}, edit dst: dst.as_mut_slice())"
        else:
            code+=f"""	var f: FixedArray[u32, {n}]=fixed_new()
	var ends: FixedArray[u32, {n}]=fixed_new()
	var shape: FixedArray[u32, {3*n+10}]=fixed_new()
"""
            args="edit f: f.as_mut_slice(), edit ends: ends.as_mut_slice(), edit shape: shape.as_mut_slice(), edit dst: dst.as_mut_slice()"
            if op=="menu": call=f"at_bar_menu_nodes(p: {lit(p)}, {args})"
            else:
                link=f"links: {b}, " if op=="check" else ""
                call=f"at_{op}_ios_plan(p: {lit(p)}, log: {lit(log)}, origin: {a}, {link}{args})"
        pieces.append(code+f"\tlet n={call}\n\treturn n=={len(expected)} and dst.as_slice().eq_at(0,{lit(expected)})\n")
    for i,(ids,binding,pairs) in enumerate(recorded("SITES")):
        code=f"""
pub fn test_sites_{i}() -> bool:
	facets fuel
	var ids: FixedArray[u32, {max(1,len(ids))}]=fixed_new()
	var pairs: FixedArray[u32, {max(1,len(pairs))}]=fixed_new()
"""
        for j,v in enumerate(ids): code+=f"\tids[{j}]={v}\n"
        code+=f"\tlet n=at_ios_admission_refusal_sites(ids: ids.as_slice().take({len(ids)}), binding: {binding}, edit pairs: pairs.as_mut_slice())\n"
        for j,v in enumerate(pairs): code+=f"\tif pairs[{j}]!={v}: return false\n"
        pieces.append(code+f"\treturn n=={len(pairs)//2}\n")
    return "".join(pieces)

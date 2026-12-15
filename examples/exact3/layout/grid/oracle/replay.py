"""Compile recorded Rust requests and answers into K replay tests."""
import os, re
from pathlib import Path

def fixtures(work):
    ref = Path(os.environ["GRID_REF"])
    unit = (ref/"src/named_lines.rs").read_text().split("mod tests {", 1)[1].rsplit("}", 1)[0]
    unit = unit.replace("use super::*;", "")
    repeat = (ref/"tests/grid_solver/repeated_lines.rs").read_text().replace("use super::*;", "")
    support = (ref/"tests/grid_solver.rs").read_text()
    code = "\n".join(re.search(r"(?ms)^fn "+name+r"\(.*?^}", support)[0] for name in ("source","length","px"))
    cases = re.findall(r"#\[test\]\s+fn (\w+)", unit+repeat)
    assert len(cases) == 7
    code += (unit+repeat).replace("#[test]", "")+"\nfn fixtures() {\n"
    for case in cases:
        code += f'println!("case\\t{case}"); {case}();\n'
    (work/"fixtures.rs").write_text(code+"}\n")
    os.environ["TRACE_DIR"] = str(work)

def literal(h):
    def byte(x):
        if 32 <= x <= 126 and x not in (34,92):
            return chr(x)
        return f"\\x{x:02x}"
    return 'b"' + ''.join(map(byte, bytes.fromhex(h))) + '"'

def inputs(i, write=False, include_buckets=True):
    return ", ".join(("edit " if write else "")+f"{k}: {k}{i}" for k in
                     ("keys","buckets","entries","lines") if k!="buckets" or include_buckets)

def create(i):
    return [f"var {k}{i}: Arena[{ty}]=arena_new(0)" for k,ty in
            (("keys","u8"),("buckets","u32"),("entries","GdEntry"),("lines","GdOccurrence"))]

def replay(rows):
    groups, valid = [], []
    for step,row in enumerate(rows):
        op,*data = row.split("\t")
        if op=="valid":
            valid.append(f"if gd_valid_name({literal(data[0])})!={data[1]}: return false")
            continue
        if op=="case":
            code=[]
            groups.append((data[0],code))
            continue
        i=data[0]
        if op in ["split","new","clone"]:
            code.extend(create(i))
        if op=="new":
            code.append(f"var n{i}: u32=0")
        elif op=="split":
            _,s,rep,copies,sizes=data
            code += [f"var sizes{i}: Arena[u8]=arena_new(0)",
                     f"var n{i}=gd_split({inputs(i,True)}, edit sizes: sizes{i}, s: {literal(s)}, repeated: {rep}, repetitions: {copies}, key_limit: 2147483647)"]
            if sizes=="grid-line":
                code.append(f"if n{i}!=0: return false")
            else:
                code.append(f"if n{i}==0 or not gd_same(bytes: sizes{i}, expected: {literal(sizes)}): return false")
        elif op=="areas":
            a,b,lens,s,ok=data
            ns=lens.split(",") if lens else []
            code.append(f"var rows{step}: FixedArray[u32, {max(1,len(ns))}]=fixed_new()")
            code.extend(f"rows{step}[{idx}]={n}" for idx,n in enumerate(ns))
            for i,cols in [(a,"false"), (b,"true")]:
                code.extend(create(i))
                code += [f"var n{i}=gd_areas({inputs(i,True)}, s: {literal(s)}, lengths: rows{step}.as_slice().take({len(ns)}), columns: {cols})",
                         f"if (n{i}!=0)!={ok}: return false"]
        elif op=="extent":
            s,r,c=data
            code.append(f"if gd_area_tracks(first: {literal(s)}, rows: {r})!={(int(r)<<32)+int(c)}: return false")
        elif op=="set":
            code.append(f"n{i}=gd_tracks({data[1]})")
        elif op in ["clone","merge"]:
            j=data[1]
            if op=="clone":
                code.append(f"var n{i}: u32=0")
            code += [f"var buf{step}: FixedArray[u8, 512]=fixed_new()",
                     f"var tmp{step}: FixedArray[u32, 128]=fixed_new()",
                     f"let len{step}=entries{j}.len*2+lines{j}.len+1",
                     f"if not gd_export({inputs(j,False,False)}, tracks: n{j}, edit dst: buf{step}.as_mut_slice().take_mut(keys{j}.len), edit meta: tmp{step}.as_mut_slice().take_mut(len{step})): return false",
                     f"let high{step}=gd_merge({inputs(i,True)}, src: buf{step}.as_slice().take(keys{j}.len), meta: tmp{step}.as_slice().take(len{step}))",
                     f"if high{step}==4294967295: return false",
                     f"if n{i}<high{step}: n{i}=high{step}"]
        elif op=="query":
            _,kind,a,b,x,y,count,flag,l,r=data
            code.append(f"if not gd_expect({inputs(i)}, tracks: n{i}, op: {kind}, a: {literal(a)}, b: {literal(b)}, x: {x}, y: {y}, count: {count}, flag: {flag}, left: {l}, right: {r}): return false")
        else:
            raise ValueError(row)
    groups.append(("identifiers",valid))
    for i,(name,code) in enumerate(groups):
        yield f"pub fn test_gd_{i}_{name}() -> bool:\n\tfacets no_gc, fuel\n\t"+"\n\t".join(code)+"\n\treturn true\n"

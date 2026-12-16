"""Compile the actual readback checks beside the native generated bindings."""
import json, hashlib
from pathlib import Path

def compare(work,tests,args,run):
    directory=tests/"typography"
    ref=(work/"reference.inc").read_text()
    common=Path("oracle/reference.rs").read_text()
    parts=[ref.split("fn harvested_geometry")[0],common[common.index("fn exact("):common.index("fn hex(")]]
    for name in ["ink","spacing"]:
        text=(directory/(name+".rs")).read_text()
        check=text.split("|row| {",1)[1].split("        },\n        (",1)[0]
        parts.append("fn "+name+"(row:&Value,sizes:&RefCell<BTreeSet<u32>>)->Vec<String>{"+check+"}")
    check=ref.split("fn paragraph_checks(",1)[1].split("let mut refused=Vec::<String>::new();",1)[1].split("paragraph_record(",1)[0]
    parts.append("fn paragraph(row:&Value,expected_lines:usize)->Vec<String>{let mut refused=vec![];"+check+"refused}")
    rows=list(map(json.loads,Path("oracle/probes.jsonl").read_text().splitlines()))
    markers=[r for r in rows if r[0]=="marker"]
    flags=[r for r in rows if r[0]=="build"]
    def literal(text):
        return "b"+json.dumps(text).replace("\\u0000","\\0")
    parts.append("const PROBES:&[(bool,&[u8],&[u8])]=&["+ ",".join(
        "("+str(m[-2]).lower()+","+literal(m[-1])+","+literal("".join("-D\0"+f+"\0" for f in b[3]))+")"
        for m,b in zip(markers,flags))+"];")
    code="\n".join(parts)
    (work/"checks.inc").write_text(code)
    harness=Path("oracle/generated.rs").read_bytes()
    (work/"generated.rs").write_bytes(harness)
    run(args+["-O","generated.rs","-L",".","-lstatic=typography","-o","generated"])
    result=json.loads(run(["./generated"]))
    result["sha256"]=hashlib.sha256(harness+code.encode()).hexdigest()
    assert all(n>=1000000 for n in result["compared"].values())
    print("Generated comparisons",result["compared"],flush=True)
    return result

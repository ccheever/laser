"""Poison returned K values in the disposable observer, before Rust can use them."""
import hashlib,json,os,re,subprocess,sys
from pathlib import Path
from check import build
methods=re.compile(r"\bfn (\w+)\(")
calls=re.compile(r"kg::(?:bank::)?(p3_\w+)\(|(?:self\.0\.borrow_mut\(\)|bank)\.(load|matches|read|count)\(")
# The first call can be an allocator or a cursor. Change the actual result
# that crosses this entry, avoiding a synthetic loop or an allocator fault.
selected={"parts.contact":"p3_part_contact","parts.nearest":"p3_patch_nearest",
          "triangles.query_triangles":"p3_query_corner","tables.decode":"p3_shapes_decode",
          "tables.encode":"p3_shapes_encode","query.query_checked":"p3_query_fill"}
def inventory(file,text):
    found=list(methods.finditer(text))
    for i,m in enumerate(found):
        label=file+"."+m[1]
        limit=found[i+1].start() if i+1<len(found) else len(text)
        choices=list(calls.finditer(text,m.end(),limit))
        for c in choices:
            name=c[1] or c[2]
            if name!=selected.get(label,name): continue
            at=c.end()
            depth=1
            while depth:
                depth+=(text[at]=="(")-(text[at]==")")
                at+=1
            assert text[at:at+9]==".unwrap()",(label,name)
            yield (label,name,c.start(),at+9)
            break

def instrument(file,text):
    for label,name,a,b in reversed(list(inventory(file,text))):
        value=text[a:b]
        fault="1u32" if name=="p3_shapes_seal" else "Default::default()"
        text=text[:a]+'({ let answer='+value+'; if std::env::var("P3_EDGE").as_deref()==Ok("'+label+'"){'+fault+'}else{answer} })'+text[b:]
    return text

def audit():
    folder=Path("geometry/oracle/adapter")
    expected=Path("geometry/oracle/vectors.txt").read_bytes()
    clean=subprocess.run(["./record"],cwd=build,check=True,capture_output=True)
    assert clean.stdout==expected
    results={}
    for p in sorted(folder.glob("*.rs")):
        for label,call,a,b in inventory(p.stem,p.read_text()):
            if p.stem in ("read","visit","packet"): continue  # original queries target
            proc=subprocess.run(["./record"],cwd=build,env=dict(os.environ,P3_EDGE=label),
                                capture_output=True,timeout=120)
            changed=proc.stdout!=expected or proc.returncode!=0
            print("route",label,call,proc.returncode,changed,flush=True)
            results[label]=dict(call=call,exit=proc.returncode,detected=changed,
                                output=hashlib.sha256(proc.stdout).hexdigest())
    manifest=dict(line.split() for line in Path("geometry/oracle/retained/routes.txt").read_text().splitlines())
    assert {label:r["call"] for label,r in results.items()}==manifest
    inert=[label for label,r in results.items() if not r["detected"]]
    assert not inert,inert
    return results

"""Run in kmutate's copy. Replay every vector reaching the requested file."""
from pathlib import Path
import json, os, re, subprocess, sys, tempfile

def render(lines):
    tests=[]
    for i in range(0,len(lines),12):
        body="".join(f"\tif not ({x}): return false\n" for x in lines[i:i+12])
        tests.append(f"\npub fn test_seam_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar buf: FixedArray[u8,1024]=fixed_new()\n{body}\treturn true\n")
    return "".join(tests)

def focus(key):
    modules = Path("order").read_text().split() + Path("order-native").read_text().split()
    assert key in modules
    decls, roots = {}, set()
    for module in modules + ["oracle/tests","oracle/native","oracle/guards","oracle/native_guards","oracle/audit_guards"]:
        src = Path(module+".lsrk").read_text()
        for p in re.split(r"(?m)(?=^(?:pub )?(?:fn|record|sum|const) )", src):
            m = re.match(r"(?:pub )?(?:fn|record|sum|const) (\w+)", p)
            if m:
                assert m[1] not in decls, m[1]
                decls[m[1]]=p.replace("@export_abi","")
                if module == key:
                    roots.add(m[1])
    def names(s):
        return set(re.findall(r"\b\w+\b",s)) & decls.keys()
    deps = {name:names(body) for name, body in decls.items()}
    def close(ids):
        todo=list(ids)
        while todo:
            more=deps[todo.pop()]-ids
            ids.update(more)
            todo.extend(more)
        return ids
    hits = set(roots)
    while True:
        more={n for n,d in deps.items() if d & hits}-hits
        if not more: break
        hits.update(more)
    cases=[x for x in Path("oracle/vectors.txt").read_text().splitlines() if names(x) & hits]
    assert cases,key
    guards=[n+"()" for n in sorted(hits) if n.startswith("seam_guard_")]
    needed=close(names("\n".join(cases+guards))|roots)
    code="\n".join(v for n,v in decls.items() if n in needed)
    if key=="lib":
        # In separate tests, force each Plan failure independently. Leave
        # all original calls and their stock vector comparisons in place.
        for name in ("plan_untyped_json", "plan_value_release"):
            signature=decls[name].splitlines()[0]
            fail=name+"_failed"
            source=decls["seam_lib_untyped"].replace(name+"(",fail+"(").replace("seam_lib_untyped","probe_"+fail)
            code+="\n"+signature.replace(name, fail)+"\n\tfacets no_gc, fuel\n\treturn false\n"
            code+="\n"+source
            guards.append(r'probe_'+fail+r'(data: b"\x04\x00\x00\x00",edit output: buf.as_mut_slice())==SEAM_NONE')
    return code+render(guards+cases),len(cases),len(guards)

if __name__=="__main__":
    source,count,private=focus(sys.argv[1])
    with tempfile.TemporaryDirectory() as d:
        p=Path(d)/"fault.lsrk"
        p.write_text(source)
        r=subprocess.run([os.environ["LASER"],"test",p,"--target=native64","--json"],text=True,capture_output=True)
        print(count,private,r.stdout[-400:],r.stderr[-400:])
        j=json.loads(r.stdout)
        assert j["ok"] and r.returncode==0 and len(j["arms"])==3

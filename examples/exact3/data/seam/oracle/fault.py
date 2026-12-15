"""Run in kmutate's copy. Replay every vector reaching the requested file."""
from pathlib import Path
import json, os, re, subprocess, sys, tempfile

def render(lines):
    tests=[]
    for i in range(0,len(lines),12):
        body="".join(f"\tif not ({x}): return false\n" for x in lines[i:i+12])
        tests.append(f"\npub fn test_seam_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar buf: FixedArray[u8,4096]=fixed_new()\n{body}\treturn true\n")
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
    if key in ("lib","encoding","grants"):
        extra,probes=failure_probes(key,decls)
        code+=extra
        guards.extend(probes)
    return code+render(guards+cases),len(cases),len(guards)

def failure_probes(key,decls):
    code=""
    guards=[]
    if key=="encoding":
        # Simulate allocation failure when installing the trie's root.
        fn=decls["seam_key_insert"].replace("seam_key_insert","probe_root_failure")
        assert "nodes.push(0)" in fn
        code+="\n"+fn.replace("nodes.push(0)","false",1)
        code+="\nfn seam_guard_root_failure() -> bool:\n\tfacets no_gc, fuel\n\tvar nodes: Arena[u32]=arena_new(0)\n\treturn not probe_root_failure(key: b\"x\",edit nodes:)\n"
        guards.append("seam_guard_root_failure()")
    if key=="grants":
        # Force the lower-level checker to admit anything. The seam must
        # reject missing origins and unrelated families before calling it.
        code+="\n"+decls["gr_check"].splitlines()[0].replace("gr_check","probe_permit")+"\n\tfacets no_gc, fuel\n\treturn 1\n"
        code+="\n"+decls["seam_grants_admitting"].replace("seam_grants_admitting","probe_admit").replace("gr_check(","probe_permit(")
        code+="""
fn seam_guard_early_refusal() -> bool:
    facets no_gc, fuel
    var a: FixedArray[u8,256]=fixed_new()
    var b: FixedArray[u8,256]=fixed_new()
    var c: FixedArray[u8,256]=fixed_new()
    var d: FixedArray[u8,256]=fixed_new()
    let read=b"net.fetch https://a.com"
    let other=b"secret.keep k"
    if probe_admit(spec: read,scope: read,url: b"!",scoped: false,sun_path: 104,edit host: a.as_mut_slice(),edit t: b.as_mut_slice(),edit tmp: c.as_mut_slice(),edit error: d.as_mut_slice())!=0: return false
    if probe_admit(spec: other,scope: other,url: b"https://a.com",scoped: false,sun_path: 104,edit host: a.as_mut_slice(),edit t: b.as_mut_slice(),edit tmp: c.as_mut_slice(),edit error: d.as_mut_slice())!=0: return false
    return probe_admit(spec: read,scope: read,url: b"https://a.com",scoped: false,sun_path: 104,edit host: a.as_mut_slice(),edit t: b.as_mut_slice(),edit tmp: c.as_mut_slice(),edit error: d.as_mut_slice())!=0
""".replace("    ","\t")
        guards.append("seam_guard_early_refusal()")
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
    return code,guards

def probes(source,key):
    pieces=re.split(r"(?m)(?=^(?:pub )?fn )",source)
    functions={}
    for piece in pieces:
        m=re.match(r"(?:pub )?fn (\w+)",piece)
        if m:
            functions[m[1]]=piece.split("@export_abi")[0].split("\n//")[0]
    code,checks=failure_probes(key,functions)
    if key=="encoding":
        extra,guards=failure_probes("grants",functions)
        code+=extra
        checks+=guards
    return code,checks

if __name__=="__main__":
    source,count,private=focus(sys.argv[1])
    with tempfile.TemporaryDirectory() as d:
        p=Path(d)/"fault.lsrk"
        p.write_text(source)
        r=subprocess.run([os.environ["LASER"],"test",p,"--target=native64","--json"],text=True,capture_output=True)
        print(count,private,r.stdout[-400:],r.stderr[-400:])
        j=json.loads(r.stdout)
        assert j["ok"] and r.returncode==0 and len(j["arms"])==3

from pathlib import Path
import os, re, sys, json, shutil, subprocess, hashlib, platform

env = os.environ
work = Path(env["CORE_WORK"]).resolve()
laser = env["LASER"]
tree = work/"tree"
module = Path("apple/tool/src/build/core_product.rs")
commands = []
mode = sys.argv[1:] or ["check"]
assert mode in [["check"],["build"],["bench"],["refresh"],["replay"]]

def run(*args, cwd=work, log=None, extra=None):
    cmd = list(map(str,args))
    label = " ".join(cmd).replace(laser,"laser").replace(str(work),"$WORK").replace(str(Path.cwd()),".").replace(str(work.parent),"$TARGET")
    label=label.replace(sys.executable,"python3")
    commands.append(label)
    print(label,flush=True)
    e = env.copy()
    if cmd[0]==laser and e.get("AT_SDKROOT"): e["SDKROOT"]=e["AT_SDKROOT"]
    r = subprocess.run(cmd,cwd=cwd,env={**e,**(extra or {})},capture_output=True,text=True)
    if log: (work/log).write_text(r.stdout+r.stderr)
    if r.returncode: raise RuntimeError(r.stdout[-2500:]+r.stderr[-2400:])
    return r.stdout

def prepare():
    src = Path(env["RUST_TREE"]).resolve()
    if tree.exists():
        assert (work/"core-copy").exists() and tree!=src and tree not in src.parents
        shutil.rmtree(tree)
    (work/"core-copy").touch()
    shutil.copytree(src,tree,symlinks=True,ignore=lambda p,n: {".git","target"} if Path(p)==src else set())
    run("git","init","-q",cwd=tree)

def harvest():
    original=(tree/module).read_bytes()
    try:
        (tree/module).write_bytes(original+b"\n#[cfg(test)] mod core_oracle {\n"+Path("oracle/harvest.rs").read_bytes()+Path("oracle/regression.rs").read_bytes()+b"\n}\n")
        output=work/"actual.json"
        output.unlink(missing_ok=True)
        s=run("cargo","test","--offline","--locked","-p","exact-apple-tool","--lib","core_harvest",cwd=tree,log="oracle.log",extra={"CORE_OUTPUT":str(output)})
        assert "1 passed; 0 failed" in s
        if mode==["refresh"]: shutil.copyfile(output,"oracle/vectors.json")
        more=work/"extra.json"
        if mode==["refresh"]: shutil.copyfile(more,"oracle/regression.json")
        assert more.read_bytes()==Path("oracle/regression.json").read_bytes()
        assert output.read_bytes()==Path("oracle/vectors.json").read_bytes()
    finally:
        (tree/module).write_bytes(original)

def production(legacy=False):
    shutil.copyfile("../types.lsrk",work/"types.lsrk")
    imports=set()
    lines=[]
    snapshot=max(Path("../../../base/snapshot").glob("[0-9]*"))
    for path in Path("order").read_text().splitlines():
        if legacy and path=="owner.lsrk": continue
        p=Path(path)
        if path.startswith("vendor/base/"):
            assert p.read_bytes()==(snapshot/p.name).read_bytes(), path
        if path.startswith("vendor/modules/"):
            ref=Path("../../..")/path[7:]
            if not ref.exists(): ref=Path("../packages")/path
            assert p.read_bytes()==ref.read_bytes(),path
        for line in p.read_text().splitlines():
            if line.startswith('from "types.lsrk" import '): imports.update(line.split(" import ")[1].split(", "))
            elif not line.startswith('from "'): lines.append(line)
    print("base",snapshot.name,flush=True)
    return 'from "types.lsrk" import '+', '.join(sorted(imports))+'\n'+'\n'.join(lines)+'\n'

def build(name,*flags):
    s=run(laser,"build",name+".lsrk","--release","--lean",*flags,log=name+".build")
    a,b=map(int,re.search(r"(\d+)/(\d+) (?:CheckIr|sites Lean-certified)",s).groups() if "CheckIr" in s else re.search(r"LEAN (\d+)/(\d+)",s).groups())
    return dict(approved=a,residual=b-a)

def lit(s):
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in (s.encode() if isinstance(s,str) else s))+'"'

def framed(args):
    return b"".join(len(a.encode()).to_bytes(4,"little")+a.encode() for a in args)

def compare(call,expected):
    n=len(expected)
    return f"""var dst: FixedArray[u8,{max(n,1)}]=fixed_new()
let got={call}, edit dst: dst.as_mut_slice())
return got=={n} and dst.as_slice().eq_at(0,{lit(expected)})"""

def case(row):
    kind,*v=row
    if kind=="minimal":
        b,c,p,value=v
        return f"return at_core_no_std(bits: {b}, catalogue: {lit(c)}, piece: {lit(p)})=={str(value).lower()}"
    if kind=="admit":
        d,c,p,a,b=v
        assert (a,b)==("exact-apple-"+p,"exact_apple_"+p)
        return f"return at_core_admit(catalogue: {lit(c)}, piece: {lit(p)})=={['session','transport','shown','inputs'].index(p)+1}"
    if kind=="refuse":
        c,p,msg=v
        a=f"catalogue: {lit(c)}, piece: {lit(p)}"
        return f"if at_core_admit({a})!=0: return false\n"+compare(f"at_core_finding({a}",msg.encode())
    if kind in ("dynamic","recipe"):
        d,t,c,p,*tail,args=v
        a=f"directory: {lit(d)}, target: {lit(t)}, catalogue: {lit(c)}, piece: {lit(p)}"
        if kind=="recipe":
            b,l=tail
            return compare(f"at_core_archive_recipe({a}, bits: {b}, present: {str(l is not None).lower()}, links: {lit(l or '')}",framed(args))
        extra,=tail
        init="var cuts: FixedArray[u32,4]=fixed_new()\n"
        for j in range(len(extra)): init+=f"cuts[{j}]={len(''.join(extra[:j+1]))}\n"
        return init+compare(f"at_core_dynamic_recipe({a}, names: {lit(''.join(extra))}, ends: cuts.as_slice().take({len(extra)})",framed(args))
    def flag(b): return str(b).lower()
    if kind=="selection":
        tag,obs,state,flags,suffix,paths=v
        init=f"let state=at_core_initial(tag: {tag}, observed: {flag(obs)}, development: {flag(obs)})\nif state!={state} or at_core_traits(state)!={flags}: return false\n"
        return init+f"var name: FixedArray[u8,32]=fixed_new()\nif at_core_suffix(state:, edit dst: name.as_mut_slice())!={len(suffix)} or not name.as_slice().eq_at(0,{lit(suffix)}): return false\n"+compare("at_core_mark(state:",framed(paths))
    if kind=="plist":
        state,s,t=v
        return compare(f"at_core_named(state: {state}, plist: {lit(s)}",t.encode())
    if kind=="promote":
        state,promoted,tier,stress=v
        return f"let changed=at_core_change(state: {state}, op: 0, yes: true)\nlet flags=at_core_traits(changed)\nreturn (changed!={state})=={flag(promoted)} and ((flags&2)!=0)=={flag(tier)} and ((flags&32)!=0)=={flag(stress)}"
    if kind=="frameworks":
        state,worlds,canvas,engine,args=v
        return f"let change=at_core_change(state: {state}, op: 1, yes: {flag(worlds)})\n"+compare(f"at_core_frameworks(state: change, canvas: {flag(canvas)}, engine: {flag(engine)}",framed(args))
    if kind=="image":
        state,images,captured,worker,h,r=v
        return compare(f"at_core_image_sizes(state: {state}, images: {flag(images)}, captured: {flag(captured)}, worker: {flag(worker)}",framed([h,r]) if h else b"")
    if kind=="registry":
        state,router,images,text,stress,h,r,links=v
        prefix=f"let stage=at_core_register(state: {state}, images: {flag(images)}, select_control: false, reusable: false)>>32\nif (stage==1)!={flag(links)}: return false\n"
        return prefix+compare(f"at_core_registry(state: {state}, router: {flag(router)}, images: {flag(images)}, text: {lit(text)}, stress: {lit(stress)}",framed([h,r]) if h!="header" else b"")
    if kind=="tier":
        app,obs,tier,stress,used,paths=v
        a=", ".join(x+": "+flag(y) for x,y in zip(["promotions","typography","native_hints","head","landmarks","scopes"],obs))
        return f"let state=at_core_tier2_check({a})&255\nlet flags=at_core_traits(state)\nif ((flags&2)!=0)!={flag(tier)} or ((flags&32)!=0)!={flag(stress)}: return false\n"+compare("at_core_mark(state:",framed(paths))
    if kind=="headers":
        app,obs,tier,stress,used,vectors,index,(h,swift),(eh,es)=v
        a=", ".join(x+": "+flag(y) for x,y in zip(["promotions","typography","native_hints","head","landmarks","scopes"],obs))
        return f"""let request=at_core_tier2_check({a})
let state=request&255
let flags=at_core_traits(state)
if ((flags&2)!=0)!={flag(tier)} or ((flags&32)!=0)!={flag(stress)} or ((request>>8)&255)!={index}: return false
return at_core_tier2_headers(state:, vectors: {flag(vectors)}, h: {lit(h)}, swift: {lit(swift)}, expected_h: {lit(eh)}, expected_swift: {lit(es)})=={flag(used)}"""
    if kind=="reference":
        i,msg=v
        return "var job: FixedArray[u32,3]=fixed_new()\n"+compare(f'at_core_product(request: {i}, completed: 0, reference: true, app: b"", source: b"", edit job: job.as_mut_slice()',msg.encode())+" and job[1]==1"
    if kind=="bad_path":
        return compare('at_core_error(issue: 1, library: b""',v[0].encode())
    if kind=="artifact":
        s,lib,expected=v
        return compare(f"at_core_artifact(messages: {lit(s)}, library: {lit(lib)}",(expected or "").encode())
    raise ValueError(kind)

def tests():
    rows=json.loads(Path("oracle/vectors.json").read_text())
    body=""
    for i,row in enumerate(rows):
        body+=f"pub fn test_core_{i}() -> bool:\n\t"+case(row).replace("\n","\n\t")+"\n"
    private=Path("oracle/private.lsrk").read_text()
    return body+private,len(rows)+private.count("pub fn test_")

def bench():
    source=(Path(env["RUST_TREE"])/module).read_text()
    spec=source[source.index("pub struct CoreArchivePlan"):source.index("/// Build the exact")]
    make=Path("oracle/harvest.rs").read_text().split("fn plan",1)[1].split("#[test]",1)[0]
    # Use the actual struct and method unchanged, initializing the fields
    # outside the timed loop without pulling in the whole contract compiler.
    make=make[:make.index("    let mut p")] + """
    CoreArchivePlan {
        target: String::new(), deployment_target: None, catalogue: catalogue.into(), piece: piece.into(),
        development:bit(0), images:bit(1), worlds:bit(2), tier2:bit(3), gestures:bit(4),
        tier2_stress_lab:bit(5), literal_colours:bit(6), debug_info:bit(7), appkit_host:bit(8),
        mac_reader:bit(9), host_requires_std:bit(10), ibex_carrier:bit(11), app_modules:bit(12),
        app_module_views:bit(13), worker_haptics:bit(14), clipboard_writer:bit(15),
        bar_menus:bit(16), date_picker:bit(17), select_control:bit(18),
        mac_store:bit(19).then(PathBuf::new), mac_store_sources:vec![]
    }
}
"""
    (work/"minimal.rs").write_text(spec+"fn plan"+make)
    shutil.copyfile("oracle/bench.rs",work/"bench.rs")
    run("rustc","--edition=2021","-O","bench.rs","-L",".","-lstatic=coreport","-o","bench")
    result=run(sys.executable,Path("oracle/bench.py").resolve())
    Path("benchmark.json").write_text(result)
    print(result)

def replay(name,body,suite):
    n=suite.count("pub fn test_")
    (work/(name+".lsrk")).write_text(body+suite)
    r=json.loads(run(laser,"test",name+".lsrk","--json","--pilot-fuel","50000000",log=name+".log"))
    entry,=r["entries"]
    assert r["ok"] and not r["entry_errors"] and r["passed"]==n and entry["status"]=="complete"
    assert r["arms"]==["native-o3","native-asan-ubsan","pilot"] and not r["fuel_exhausted"]
    portable=name+"_portable"
    (work/(portable+".lsrk")).write_text(body+suite.replace("pub fn test_","@export_abi\npub fn test_"))
    wasm=build(portable,"--target=wasm32","-o",name+".wasm")
    wasm["passed"]=int(run("node",Path("oracle/wasm.js").resolve(),name+".wasm",n).split()[0])
    result=dict(arms=r["arms"],passed=n,wasm=wasm,suite_sha256=hashlib.sha256(suite.encode()).hexdigest())
    print(result,flush=True)
    return result

def scaffold():
    def lines(group):
        return sum(len(p.read_text().splitlines()) for p in group)
    return dict(adapter=lines(Path("oracle/adapter").glob("*.rs")),
                harness=lines([Path("check.sh")]+[p for p in Path("oracle").iterdir() if p.suffix in (".rs",".py",".js",".lsrk")]),
                borrowed_loader_adapter=lines([Path("vendor/loader/oracle/adapter/loaded.rs")]))

def stages():
    import loader, regressions, owner_sweep, streams
    body=production()
    history=loader.source()+"\n"
    (work/"core.lsrk").write_text(body)
    (work/"history.lsrk").write_text(history)
    pin=run(laser,"--version").strip()
    origin=json.loads(Path("oracle/origin.json").read_text())
    if mode not in (["replay"],["build"]):
        assert origin["pin"]==env.get("EXACT3_PIN",origin["pin"])
        for name,digest in origin["sha256"].items():
            assert hashlib.sha256((Path(env["RUST_TREE"])/name).read_bytes()).hexdigest()==digest,name
    evidence=dict(exact3_pin=origin["pin"],compiler_pin=re.search("git=([a-f0-9]+)",pin)[1],
                  rustc=run("rustc","--version").strip(),host=platform.platform(),commands=commands,
                  scaffold_lines=scaffold(),source_sha256=hashlib.sha256(body.encode()).hexdigest())
    evidence["rung1"]=build("core","--static-lib","libcoreport.a","--emit-abi","abi")
    evidence["history"]=build("history","--static-lib","libhistory.a","--emit-abi","loaderabi")
    if mode==["build"]: return
    if mode==["bench"]: return bench()
    if mode!=["replay"]:
        prepare()
        harvest()
    suite,_=tests()
    extra=regressions.extra(case)
    guard=regressions.guard(lit) if mode!=["replay"] else ""
    fixed=Path("oracle/owner_cases.lsrk").read_text()
    evidence["replay"]=replay("cases",body,suite+extra+guard+fixed)
    evidence["loader_tests"]=replay("copies_test",history,Path("vendor/loader/oracle/history.lsrk").read_text())
    if mode!=["check"]: return
    sweep,challenges=owner_sweep.recorded(production(True),suite,extra,evidence["compiler_pin"],work)
    owner=owner_sweep.survey(body,suite+extra+fixed,evidence["compiler_pin"],work)
    import owner_guards
    guards=owner_guards.verify(owner,body,work)
    evidence["rung2"]=dict(vectors=sum(len(json.loads(Path("oracle",p).read_text())) for p in ["vectors.json","regression.json"]),
        sweep=sweep["sha256"],mutations=challenges,owner=dict(hashes=owner["hashes"],initial_refused=sum(x["result"]=="refused" for x in owner["rows"]),guards=guards),
        differential=streams.compare(run,work,Path(env["RUST_TREE"])/module))
    run(sys.executable,"-B",Path("oracle/join.py").resolve(),extra={"AT_WORK":str(work),
        **({"SDKROOT":env["AT_SDKROOT"]} if env.get("AT_SDKROOT") else {})},log="joined.log")
    evidence["join"]=json.loads((work/"combined.json").read_text())
    (work/"staged.json").write_text(json.dumps(evidence,indent=2))
    return evidence

def main():
    import integration
    evidence=stages()
    if mode!=["check"]: return
    rows=integration.collect()
    (work/"runs.json").write_text(json.dumps(rows,indent=2))
    publish(evidence,rows)

def publish(evidence,rows):
    import integration
    evidence["rung3"]=rows
    Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
    integration.validate(rows)
    print("Stock and linked outcomes agree. See rung3 for exclusions and failures.")

if __name__=="__main__": main()

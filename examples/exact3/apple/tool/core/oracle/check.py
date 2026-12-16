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
    label = " ".join(cmd).replace(laser,"laser").replace(str(work),"$WORK").replace(str(Path.cwd()),".")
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
        (tree/module).write_bytes(original+b"\n#[cfg(test)] mod core_oracle {\n"+Path("oracle/harvest.rs").read_bytes()+b"\n}\n")
        output=work/"actual.json"
        output.unlink(missing_ok=True)
        s=run("cargo","test","--offline","--locked","-p","exact-apple-tool","--lib","core_harvest",cwd=tree,log="oracle.log",extra={"CORE_OUTPUT":str(output)})
        assert "1 passed; 0 failed" in s
        if mode==["refresh"]: shutil.copyfile(output,"oracle/vectors.json")
        assert output.read_bytes()==Path("oracle/vectors.json").read_bytes()
    finally:
        (tree/module).write_bytes(original)

def production():
    shutil.copyfile("../types.lsrk",work/"types.lsrk")
    imports=set()
    lines=[]
    snapshot=max(Path("../../../base/snapshot").glob("[0-9]*"))
    for path in Path("order").read_text().splitlines():
        p=Path(path)
        if path.startswith("vendor/base/"):
            assert p.read_bytes()==(snapshot/p.name).read_bytes(), path
        if path.startswith("vendor/modules/"):
            assert p.read_bytes()==(Path("../../..")/path[7:]).read_bytes(),path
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

def main():
    body=production()
    (work/"core.lsrk").write_text(body)
    pin=run(laser,"--version").strip()
    evidence=dict(exact3_pin=env["EXACT3_PIN"],compiler_pin=re.search("git=([a-f0-9]+)",pin)[1],
                  rustc=run("rustc","--version").strip(),host=platform.platform(),commands=commands,
                  source_sha256=hashlib.sha256(body.encode()).hexdigest())
    evidence["rung1"]=build("core","--static-lib","libcoreport.a","--emit-abi","abi")
    if mode==["build"]: return
    if mode==["bench"]: return bench()
    if mode!=["replay"]:
        prepare()
        harvest()
    suite,n=tests()
    (work/"cases.lsrk").write_text(body+suite)
    r=json.loads(run(laser,"test","cases.lsrk","--json","--pilot-fuel","50000000",log="test.log"))
    entry,=r["entries"]
    assert r["ok"] and not r["entry_errors"] and r["passed"]==n and entry["status"]=="complete"
    assert r["arms"]==["native-o3","native-asan-ubsan","pilot"] and not r["fuel_exhausted"]
    (work/"portable.lsrk").write_text(body+suite.replace("pub fn test_","@export_abi\npub fn test_"))
    wasm=build("portable","--target=wasm32","-o","cases.wasm")
    wasm["passed"]=int(run("node",Path("oracle/wasm.js").resolve(),"cases.wasm",n).split()[0])
    evidence["replay"]=dict(arms=r["arms"],passed=n,wasm=wasm)
    if mode!=["replay"]: Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
    print(evidence["replay"])
if __name__=="__main__": main()

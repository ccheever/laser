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
    return "\n".join(Path(p).read_text() for p in Path("order").read_text().splitlines())+"\n"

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
    raise ValueError(kind)

def tests():
    rows=json.loads(Path("oracle/vectors.json").read_text())
    body=""
    for i,row in enumerate(rows):
        body+=f"pub fn test_core_{i}() -> bool:\n\t"+case(row).replace("\n","\n\t")+"\n"
    return body,len(rows)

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

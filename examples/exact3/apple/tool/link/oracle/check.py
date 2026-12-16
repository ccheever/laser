from pathlib import Path
import hashlib, json, os, platform, re, shutil, subprocess, sys

root = Path.cwd()
work = Path(os.environ["LINK_LIB"]).resolve()
tree = work / "tree"
laser = os.environ["LASER"]
commands = []
mode = sys.argv[1:] or ["all"]

def run(*cmd, cwd=work, env=None, expect=0):
    args = list(map(str,cmd))
    env = dict(os.environ, **(env or {}))
    if args[0]==laser and env.get("AT_SDKROOT"):
        env["SDKROOT"]=env["AT_SDKROOT"]
    label = " ".join(args).replace(laser,"laser").replace(str(work),"$WORK").replace(str(root),".")
    print(label,flush=True)
    p=subprocess.run(args,cwd=cwd,env=env,text=True,capture_output=True)
    commands.append(dict(command=label,status=p.returncode))
    if p.returncode!=expect:
        (work/"error.log").write_text(p.stdout+p.stderr)
        raise RuntimeError(p.stdout[:900]+p.stderr[-1300:])
    return p.stdout

def harvest():
    rust=Path(os.environ["RUST_TREE"]).resolve()
    if tree.exists() and (tree/"apple/tool").is_dir() and (work/"owned").exists():
        shutil.copyfile(rust/"apple/tool/src/build/swift_link.rs",tree/"apple/tool/src/build/swift_link.rs")
        return collect()
    if tree.exists():
        if not (work/"owned").exists() or tree==rust or tree in rust.parents: raise ValueError(tree)
        shutil.rmtree(tree)
    (work/"owned").touch()
    def ignore(d,names):
        if Path(d)==rust: return {".git","target"}|{n for n in names if rust/n in work.parents}
        return set()
    shutil.copytree(rust,tree,symlinks=True,ignore=ignore)
    run("git","init","-q",cwd=tree)
    collect()

def collect(overlay=False):
    source=tree/"apple/tool/src/build/swift_link.rs"
    before=source.read_bytes()
    try:
        with source.open("a") as f:
            f.write("\n#[cfg(test)] mod link_oracle {\n"+Path("oracle/harvest.rs").read_text()+"\n}\n")
        output=work/"actual.json"
        output.unlink(missing_ok=True)
        log=run("cargo","test","--offline","--locked","-p","exact-apple-tool","--lib","link_oracle::harvest_link",cwd=tree,env={"LINK_VECTORS":str(output),"EXACT_HOURLY_PREBUILT":"cache:apple-device cache:apple-simulator","EXACT_HOURLY_PRODUCTS":str(work/"fixtures/run/products")})
        assert "1 passed; 0 failed" in log
        if mode==["capture"] and not overlay: shutil.copyfile(output,"oracle/vectors.json")
        assert output.read_bytes()==Path("oracle/vectors.json").read_bytes(), "Rust answers changed"
    finally:
        source.write_bytes(before)

from replay import test_cases

def replay(body, name="replay", bad=False):
    path=name+".lsrk"
    (work/path).write_text(body)
    result=json.loads(run(laser,"test",path,"--json","--pilot-fuel","50000000",expect=int(bad)))
    entry,=result["entries"]
    assert entry["path"]==path and entry["status"]=="complete" and not result["entry_errors"]
    assert result["arms"]==["native-o3","native-asan-ubsan","pilot"] and not result["fuel_exhausted"]
    assert result["ok"]!=bad and bool(result["failed"])==bad
    assert sorted(t["name"] for t in entry["tests"])==sorted(re.findall(r'^pub fn (test_\w+)',body,re.M))
    return result["failed" if bad else "passed"]

def main():
    if mode==["capture"]: return harvest()
    body="\n".join(re.sub(r'^from .*$',"",Path(p).read_text(),flags=re.M) for p in Path("order").read_text().splitlines())+"\n"
    body=re.sub(r"^(?:  )+",lambda m:"\t"*(len(m[0])//2),body,flags=re.M)
    (work/"link.lsrk").write_text(body)
    if mode==["syntax"]: return print(run(laser,"check","link.lsrk"))
    tests="\n".join(test_cases())+Path("oracle/private.lsrk").read_text()
    (work/"link.lsrk").write_text(body)
    build=run(laser,"build","link.lsrk","--release","--lean","--static-lib","liblink.a","--emit-abi","abi")
    print(build[:280])
    ok,total=(0,0) if "Lean CheckIr (no sites)" in build else map(int,re.search(r"(\d+)/(\d+) (?:CheckIr|sites)",build).groups())
    if mode==["bench"]:
        from timing import measure
        return measure(work,run)
    count=replay(body+tests)
    (work/"cases.lsrk").write_text(body+tests.replace("pub fn test_link_", "@export_abi\npub fn test_link_"))
    run(laser,"build","cases.lsrk","--release","--lean","--target=wasm32","-o","cases.wasm")
    assert int(run("node",root/"oracle/wasm.js",count))==count
    if mode==["build"]: return
    if mode==["adapter"]:
        from integrate import install,restore
        try:
            install()
            collect(True)
        finally: restore()
        return
    harvest()
    rejected=replay(body.replace("not has_account_origin","has_account_origin")+tests,"fault",True)
    pin=re.search("git=([0-9a-f]+)",run(laser,"--version"))[1]
    from survey import sweep
    units={}
    for file in ("paths.lsrk","sdk.lsrk","entitle.lsrk"):
        first,last=body.split(Path(file).read_text(),1)
        if file=="entitle.lsrk": units[file]=("", "\n"+"\n".join(test_cases(["entitle"])))
        else: units[file]=(first,last+tests)
    results=sweep(work,pin,units)
    evidence=dict(host=platform.platform(),compiler_pin=pin,exact3_pin=os.environ["EXACT3_PIN"],
        rustc=run("rustc","--version").strip(),source_sha256=hashlib.sha256(body.encode()).hexdigest(),
        rung1=dict(approved=ok,residual=total-ok),rung2=dict(passed_per_arm=count,wasm=count,mutation_failures=rejected,sweep={k:len(v["rows"])-1 for k,v in results.items()}),
        rung3=dict(claimed=False),commands=commands)
    Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")

if __name__=="__main__": main()

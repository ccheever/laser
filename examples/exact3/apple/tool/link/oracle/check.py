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
        raise RuntimeError(p.stdout[-2000:]+p.stderr[-2600:])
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

def collect():
    source=tree/"apple/tool/src/build/swift_link.rs"
    before=source.read_bytes()
    try:
        with source.open("a") as f:
            f.write("\n#[cfg(test)] mod link_oracle {\n"+Path("oracle/harvest.rs").read_text()+"\n}\n")
        output=work/"actual.json"
        output.unlink(missing_ok=True)
        log=run("cargo","test","--offline","--locked","-p","exact-apple-tool","--lib","link_oracle::harvest_link",cwd=tree,env={"LINK_VECTORS":str(output)})
        assert "1 passed; 0 failed" in log
        if mode==["capture"]: shutil.copyfile(output,"oracle/vectors.json")
        assert output.read_bytes()==Path("oracle/vectors.json").read_bytes(), "Rust answers changed"
    finally:
        source.write_bytes(before)

def test_cases():
    for i,(kind,*values) in enumerate(json.loads(Path("oracle/vectors.json").read_text())):
        args=[str(x).lower() for x in values]
        s,n,a,want=args
        yield f"pub fn test_link_{kind}_{i}() -> bool:\n\treturn at_link_entitle(simulator: {s}, native_views: {n}, has_account_origin: {a})=={want}\n"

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
    body="\n".join(Path(p).read_text() for p in Path("order").read_text().splitlines())+"\n"
    tests="\n".join(test_cases())
    (work/"link.lsrk").write_text(body)
    build=run(laser,"build","link.lsrk","--release","--lean","--static-lib","liblink.a","--emit-abi","abi")
    print(build[:280])
    ok,total=(0,0) if "Lean CheckIr (no sites)" in build else map(int,re.search(r"(\d+)/(\d+) (?:CheckIr|sites)",build).groups())
    if mode==["bench"]:
        from timing import measure
        return measure(work,run)
    count=replay(body+tests)
    if mode==["build"]: return
    harvest()
    rejected=replay(body.replace("not has_account_origin","has_account_origin")+tests,"fault",True)
    pin=re.search("git=([0-9a-f]+)",run(laser,"--version"))[1]
    evidence=dict(host=platform.platform(),compiler_pin=pin,exact3_pin=os.environ["EXACT3_PIN"],
        rustc=run("rustc","--version").strip(),source_sha256=hashlib.sha256(body.encode()).hexdigest(),
        rung1=dict(approved=ok,residual=total-ok),rung2=dict(passed_per_arm=count,mutation_failures=rejected),
        rung3=dict(claimed=False),commands=commands)
    Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")

if __name__=="__main__": main()

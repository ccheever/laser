import csv, hashlib, json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
parent = root.parent
work = Path(os.environ["AT_WORK"]).resolve()
tree = work / "exact3"
tool = tree / "apple/tool"
sys.path.insert(1, str(parent/"admission/oracle"))
from toolchain import linker_env
native = linker_env(work, os.environ.copy())
laser = os.environ["LASER"]
compiler = subprocess.check_output([laser, "--version"], text=True).strip()
report = dict(compiler=compiler, compiler_pin=re.search(r"git=(\w+)", compiler)[1],
              rustc=subprocess.check_output(["rustc","--version"],text=True).strip(),
              exact3_pin=os.environ.get("EXACT3_PIN"), host=platform.platform(), checks=[], rung3=False)
if os.environ.get("K_PIN") and report["compiler_pin"]!=os.environ["K_PIN"]:
    raise RuntimeError("Laser does not match K_PIN")
if not __debug__: raise RuntimeError("oracle assertions must be enabled")
cargo = ["cargo","test","--offline","--locked","-p","exact-apple-tool"]

def clean(s):
    return s.replace(sys.executable,"python3").replace(laser,"laser").replace(str(work),"$WORK").replace(str(parent),"$TOOL")

def run(name, cmd, rung=2, cwd=work, env=None, allow=False):
    print(name)
    result = subprocess.run(cmd,cwd=cwd,env=native if cmd[0]==laser else env,
                            text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    log = result.stdout
    (work/(name+".log")).write_text(log)
    row = dict(step=name,command=clean(" ".join(map(str,cmd))),rung=rung,exit=result.returncode)
    report["checks"].append(row)
    if result.returncode:
        row["output"] = clean(log[-3000:])
        if not allow: raise RuntimeError(row)
    return log,row

def join(vendor=False):
    latest = sorted((root/"../../../base/snapshot").iterdir())[-1]
    for f in Path("vendor/base").rglob("*.lsrk"):
        assert f.read_bytes()==(latest/f.name).read_bytes()
    report["base"]=latest.name
    print("base",latest.name)
    shutil.copyfile("../types.lsrk",work/"types.lsrk")
    return "\n".join(Path(f).read_text().replace('from "fields.lsrk" import base_Decimal, base_Width',"") for f in Path("order").read_text().splitlines() if not vendor or "/" in f)

def build(source, stem="access", lib="access"):
    (work/(stem+".lsrk")).write_text(source)
    log,row=run(stem,[laser,"build",stem+".lsrk","--release","--lean","--static-lib","lib"+lib+".a","--emit-abi","abi"],1)
    a,b=map(int,re.search(r"(?:LEAN )?(\d+)/(\d+)(?= CheckIr|\))",log).groups())
    row.update(approved=a,residual=b-a,sha256=hashlib.sha256(source.encode()).hexdigest())
    print(a,"approved",b-a,"residual")

def check_vectors(name,values):
    f=Path("oracle",name+".jsonl")
    data="".join(json.dumps(v,separators=(",",":"),ensure_ascii=False)+"\n" for v in values)
    assert data
    assert f.read_text()==data,name+" oracle mismatch"

def harvest():
    run("workspace",[sys.executable,"-B","oracle/workspace.py"],cwd=parent)
    tests=tool/"tests"
    source=(tests/"accessibility.rs").read_text()
    body=source[source.index("fn socket_path("):source.index("#[test]\nfn the_resident")]
    deterministic=body.replace("socket_path(fixture: &str)", "with_pid(fixture: &str, pid: u32)").replace("std::process::id()", "pid")
    (tool/"examples/access_socket.rs").write_text(body+deterministic+Path("oracle/socket.rs").read_text())
    log,row=run("socket_oracle",["cargo","run","--offline","--locked","-q","-p","exact-apple-tool","--example","access_socket"],cwd=tree)
    vectors=[json.loads(x) for x in log.splitlines() if x.startswith("[")]
    check_vectors("socket",vectors)
    row["vectors"]=len(vectors)

def lit(s):
    if isinstance(s,str): s=s.encode()
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else f'\\x{c:02x}' for c in s)+'"'

def rows(name):
    return map(json.loads,Path("oracle",name+".jsonl").read_text().splitlines())

def tests():
    result = """
pub fn test_access_bad_text() -> bool:
	facets fuel
	var d: FixedArray[u8,64]=fixed_new()
	return at_access_socket(fixture: b"\\xff", pid: 1, edit dst: d.as_mut_slice())==0
"""
    for i,(fixture,pid,value) in enumerate(rows("socket")):
        n=len(value.encode())
        result+=f"""
pub fn test_access_socket_{i}() -> bool:
	facets fuel
	var d: FixedArray[u8,{n}]=fixed_new()
	d[0]=33
	if at_access_socket(fixture: {lit(fixture)}, pid: {pid}, edit dst: d.as_mut_slice().take_mut({n-1}))!=-{n} or d[0]!=33: return false
	return at_access_socket(fixture: {lit(fixture)}, pid: {pid}, edit dst: d.as_mut_slice())=={n} and d.as_slice().eq_at(0,{lit(value)})
"""
    return result

def replay(source, cases, name="replay"):
    path=name+".lsrk"
    (work/path).write_text(source+cases)
    count=cases.count("pub fn test_")
    log,row=run(name,[laser,"test",path,"--json","--native-timeout-ms","3600000"])
    data=json.loads(log)
    assert data["ok"] and data["passed"]==count and not data["entry_errors"]
    entry,=data["entries"]
    assert entry["path"]==path and entry["status"]=="complete" and len(entry["tests"])==count
    assert data["arms"]==["native-o3","native-asan-ubsan","pilot"]
    row.update(passed=count,arms=data["arms"])
    print(count,data["arms"])
    log,row=run(name+"_wasm",[laser,"build",path,"--release","--lean","--target=wasm32","-o",name+".wasm"])
    a,b=map(int,re.search(r"(?:LEAN )?(\d+)/(\d+)(?= CheckIr|\))",log).groups())
    row.update(approved=a,residual=b-a)
    log,row=run(name+"_node",["node",parent/"admission/oracle/wasm.js",name+".wasm",str(count)])
    row["passed"]=int(log.split()[0])

def main(mode):
    source=join()
    build(source)
    if mode=="build": return
    if mode=="bench":
        from benchmark import bench
        bench(work,run)
        (work/"baseline.json").write_text(json.dumps(report,indent=2)+"\n")
        return
    import observations, joined, plans, mutate, devices
    ctx=sys.modules[__name__]
    if mode=="mutations":
        mutate.audit(ctx)
        return
    if mode=="full":
        harvest()
        plans.harvest(ctx)
        observations.harvest(ctx)
        observations.limits(ctx)
        observations.generated(ctx)
    replay(source,tests()+observations.cases(ctx)+Path("oracle/private.lsrk").read_text())
    replay(joined.graph(ctx),plans.cases(ctx)+devices.cases(ctx),"plans")
    if mode=="replay": return
    mutate.audit(ctx)
    sys.modules["check"]=ctx
    from adapter import host, probe, local
    local.exercise(ctx)
    joined.archive(ctx)
    stock=host.suites(ctx,"stock")
    host.install(ctx)
    linked=host.suites(ctx,"linked")
    host.verify_tests(ctx)
    report["matching_host_results"]=stock==linked
    report["assigned_ignored"]=sum(t[0][2] for t in stock[:3])
    report["exclusions"]=["ignored tests including assigned platform cases",
                          "terminating_an_exited_process_is_done_and_a_refused_signal_is_not (targets PID 1)",
                          "other apple/tool integration binaries"]
    probe.exercise(ctx)
    assert stock==linked,"linked suite differs from the reference"
    assert all(x[0][0] for x in [stock[0],stock[1],stock[3],stock[4]])
    assert all(not code or failed for _,code,failed in stock)
    assert compiler==subprocess.check_output([laser,"--version"],text=True).strip()
    report["differential_passed"]=True
    if any(t[1] for t in stock):
        print("Stock and linked suite failures match. Integration failed. See evidence.json.")
    else: print("Host suites matched. Platform fixtures remain unqualified.")

if __name__=="__main__":
    mode=sys.argv[1] if len(sys.argv)>1 else "full"
    if mode not in ("build","replay","bench","full","mutations") or len(sys.argv)>2:
        raise SystemExit("usage: ./check.sh [build|replay|bench|mutations]")
    try: main(mode)
    finally:
        if mode=="full": (work/"evidence.json").write_text(json.dumps(report,indent=2)+"\n")

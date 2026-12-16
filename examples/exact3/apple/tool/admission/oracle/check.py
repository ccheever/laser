import hashlib, json, os, platform, re, shutil, subprocess as sp, sys
from pathlib import Path
from toolchain import linker_env

sys.modules.setdefault("check",sys.modules[__name__])
root = Path.cwd()
work = Path(os.environ["AT_WORK"]).resolve()
tree = work/"exact3"
tool = tree/"apple/tool"
laser = os.environ["LASER"]
native = linker_env(work, os.environ.copy())
compiler = sp.check_output([laser, "--version"], text=True).strip()
evidence = dict(host=platform.platform(), compiler=compiler, compiler_pin=re.search(r"git=(\w+)", compiler)[1],
                rustc=sp.check_output(["rustc","--version"],text=True).strip(),
                exact3_pin=os.environ["EXACT3_PIN"], checks=[])
cargo = ["cargo","test","--offline","--locked","-p","exact-apple-tool"]

def run(name, cmd, rung=2, cwd=work, success=True, env=None):
    p = sp.run(cmd, cwd=cwd, stdout=sp.PIPE, stderr=sp.STDOUT, text=True,
               env=native if cmd[0]==laser else env)
    (work/(name+".log")).write_text(p.stdout)
    row = dict(step=name, command=" ".join(map(str, cmd)).replace(laser,"laser").replace(str(root),".").replace(str(work),"$WORK"),
               rung=rung, exit=p.returncode)
    evidence["checks"].append(row)
    if success is not None and (p.returncode==0)!=success:
        row["output"]=p.stdout[-2200:].replace(str(work),"$WORK")
        raise RuntimeError(row)
    return p.stdout,row

def join():
    parent=Path(os.environ.get("ADMISSION_PARENT","..")).resolve()
    snapshot = sorted((parent/"../../base/snapshot").iterdir())[-1]
    paths=sorted(Path("vendor/base").glob("*.lsrk"))
    assert paths
    for path in paths:
        assert path.read_bytes()==(snapshot/path.name).read_bytes()
    evidence["base"]=snapshot.name
    evidence["base_files"]=[p.name for p in paths]
    print("base",snapshot.name,flush=True)
    shutil.copyfile(parent/"types.lsrk",work/"types.lsrk")
    from project import standalone,extra
    assert extra()==Path("providers.lsrk").read_text()
    source='from "types.lsrk" import AtIosAdmissionRefusal\n'
    source+=standalone()+"\n"
    for path in Path("order").read_text().splitlines():
        source+="\n".join(x for x in Path(path).read_text().splitlines() if not x.startswith("from "))+"\n"
    return source

def build(source):
    (work/"admission.lsrk").write_text(source)
    log,row=run("lean",[laser,"build","admission.lsrk","--release","--lean","--static-lib","libadmission.a","--emit-abi","abi"],1)
    a,b=map(int,re.search(r"(?:LEAN )?(\d+)/(\d+)(?= CheckIr|\))",log).groups())
    row.update(approved=a,residual=b-a)
    print("Lean",a,b-a,flush=True)

def workspace():
    if not tree.exists():
        run("workspace",[sys.executable,"-B","oracle/workspace.py"],cwd=root.parent)
    shutil.copyfile("oracle/guidance.rs",tool/"examples/guidance.rs")

def harvest():
    workspace()
    from suites import restore
    restore()
    log,row=run("guidance",["cargo","run","--offline","--locked","-q","-p","exact-apple-tool","--example","guidance"],cwd=tree)
    vectors = [json.loads(x) for x in log.splitlines() if x.startswith("[")]
    row["vectors"]=len(vectors)
    assert vectors
    path=Path("oracle/guidance.jsonl")
    assert path.read_text()=="".join(json.dumps(x,ensure_ascii=False,separators=(',',':'))+"\n" for x in vectors)
    import admission_cases as recording
    import runpy
    runpy.run_path("oracle/start.py")
    log,row=run("harvest",cargo+["--lib","--","admit::sample::","--nocapture","--test-threads=1"],cwd=tree)
    row["passed"]=int(re.findall(r"test result: ok. (\d+) passed",log)[-1])
    for kind in ["ADMISSION","SITES"]:
        actual=recording.vectors(log,kind)
        assert actual==recording.recorded(kind) and actual,kind
        row[kind.lower()]=len(actual)
    return vectors

def lit(data):
    if isinstance(data,str): data=data.encode()
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in data)+'"'

def tests(vectors):
    code = ""
    for i,(raw,key,hint) in enumerate(vectors):
        val=(key+"\0"+hint).encode() if key else b""
        code+=f"""
pub fn test_guidance_{i}() -> bool:
	facets fuel
	var dst: FixedArray[u8, {max(1,len(val))}]=fixed_new()
	let n=at_format_refusal_guidance(raw: {lit(raw)}, edit dst: dst.as_mut_slice())
	return n=={len(val)} and dst.as_slice().eq_at(0,{lit(val)})
"""
    return code+Path("oracle/private.lsrk").read_text()

def replay(source, cases):
    path="replay.lsrk"
    (work/path).write_text(source+cases)
    total=cases.count("pub fn test_")
    log,row=run("replay",[laser,"test",path,"--json","--native-timeout-ms","3600000"])
    report=json.loads(log)
    assert report["ok"] and report["passed"]==total and not report["entry_errors"]
    entry,=report["entries"]
    assert entry["status"]=="complete" and not entry["error"] and len(entry["tests"])==total
    assert report["arms"]==["native-o3","native-asan-ubsan","pilot"]
    row.update(passed=total, arms=report["arms"])
    print(total,row["arms"],flush=True)
    log,row=run("wasm",[laser,"build",path,"--release","--lean","--target=wasm32","-o","suite.wasm"])
    a,b=map(int,re.search(r"(?:LEAN )?(\d+)/(\d+)(?= CheckIr|\))",log).groups())
    row.update(approved=a,residual=b-a)
    log,row=run("wasm_run",["node",root/"oracle/wasm.js","suite.wasm",str(total)])
    row["passed"]=int(log.split()[0])
    print(log.strip(),flush=True)

def compare(stock,linked):
    assert stock and len(stock)==len(linked)
    for a,b in zip(stock,linked):
        assert a["step"].removeprefix("stock_")==b["step"].removeprefix("linked_")
        for r in (a,b):
            assert r["suites"] and r["passed"] and r["failed"]==len(r["failures"]),r
            assert bool(r["failed"])==bool(r["exit"]),r
        for key in ("passed","ignored","filtered","failed","exit","suites"):
            assert a[key]==b[key],(a["step"],key,a[key],b[key],a["failures"],b["failures"])
        assert sorted(a["failures"])==sorted(b["failures"]),(a["failures"],b["failures"])
    evidence["matching_host_results"]=True
    evidence["rung3"]=False
    evidence["exclusions"]=["simulator and ignored tests","PID 1 test","other apple/tool integration targets"]

def save():
    assert compiler==sp.check_output([laser,"--version"],text=True).strip()
    Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")

def main():
    evidence["rung3"]=False
    evidence["matching_host_results"]=False
    source=join()
    evidence["source_sha256"]=hashlib.sha256(source.encode()).hexdigest()
    build(source)
    if "build" in sys.argv: return
    from benchmark import benchmark
    if "bench" in sys.argv:
        benchmark()
        Path("baseline.json").write_text(json.dumps(evidence,indent=2)+"\n")
        return
    from admission_cases import cases,recorded
    if "replay" in sys.argv:
        replay(source,tests(recorded("guidance"))+cases(lit))
        return
    vectors=harvest()
    replay(source,tests(vectors)+cases(lit))
    benchmark()
    Path("baseline.json").write_text(json.dumps({**evidence,"checks":[r for r in evidence["checks"] if r["step"] in ("lean","bench_build","bench")]},indent=2)+"\n")
    from observe import verify,names
    verify([*names,"scene_admission"],1_000_000)
    from mutate import audit
    audit()
    from link import archive,install
    from suites import restore,group
    archive()
    restore()
    stock=group("stock")
    install()
    linked=group("linked")
    from bypass import exercise
    exercise()
    compare(stock,linked)
    print("Host results match including stock failures:",[f for row in stock for f in row["failures"]])

if __name__=="__main__":
    if len(sys.argv)==1:
        try: main()
        finally: save()
    elif sys.argv[1:] in (["replay"],["build"],["bench"]): main()
    else: raise SystemExit("usage: ./check.sh [build|bench|replay]")

"""Rebuild from the lane pin. Only scratch files participate in the overlay."""
import hashlib,json,os,platform,re,shlex,subprocess,sys
from pathlib import Path
here=Path.cwd()
s=Path(os.environ["S"])
game=Path(os.environ["RUST_TREE"])/"game"
def compiler_pin():
    if os.getenv("LASER_PIN"):return os.environ["LASER_PIN"]
    if os.getenv("KPORT"):return (Path(os.environ["KPORT"])/"compiler-pin").read_text().strip()
    return "sha256:"+hashlib.sha256(Path(os.environ["LASER"]).read_bytes()).hexdigest()
laser=os.environ["LASER"]
target=Path(os.environ["CARGO_TARGET_DIR"])/"release"
e=dict(rust="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",laser=compiler_pin(),
       host=platform.platform(),commands=[])
def run(*args,cwd=s,negative=False):
    cmd=shlex.join(list(map(str,args)))
    result=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    e["commands"].append(dict(command=cmd,exit=result.returncode,cwd=str(cwd)))
    if result.returncode and not negative:
        print(cmd,result.stdout[:2400],result.stdout[-600:])
        raise SystemExit(result.returncode)
    return result.stdout
def compile_rs(name,link=False):
    args=["rustc","--edition=2021","-O","-Coverflow-checks=yes",here/f"oracle/{name}.rs","-o",s/name]
    for path in [target/"deps",*target.glob("build/*/*/out")]:
        args+=["-L","dependency="+str(path)]
    for dep in ["physics_core","math","data","core"]:
        path=target/f"libexact_game_{dep}.rlib"
        if path.exists(): args+=["--extern",f"exact_game_{dep}={path}"]
    if link: args+=["-Clink-arg="+str(s/"pc.o")]
    run(*args,cwd=game)
run("cargo","build","--offline","--locked","--release","-p","exact-game-physics-core",
    "-p","exact-game-math","-p","exact-game-core","-p","exact-game-data",cwd=game)
from join import join,reachable
if sys.argv[1:]!=["bench"]:
    run("cargo","build","--offline","--locked","-p","exact-game-physics-core",
        "-p","exact-game-math","-p","exact-game-core","-p","exact-game-data",cwd=game)
    target=target.parent/"debug"
    baseline=run("cargo","test","--offline","--locked","-p","exact-game-physics-core",cwd=game)
    e["stock_core_passed"]=sum(map(int,re.findall(r"test result: ok. (\d+) passed",baseline)))
    assert e["stock_core_passed"]==37
body=join()
(s/"pc.lsrk").write_text(body)
e["source_sha256"]=hashlib.sha256(body.encode()).hexdigest()
for arch in ["native64","wasm32"]:
    report=json.loads(run(laser,"verify","pc.lsrk","--lean","--target="+arch,"--json"))
    assert report["ok"] and report["lean_certify_ok"],report["certification_errors"][:4]
    e[arch]={k:report[k] for k in ("lean_total_sites","lean_approved_sites")}
    e[arch]["residual"]=report["lean_total_sites"]-report["lean_approved_sites"]
    print(arch,e[arch],flush=True)
run(laser,"build","pc.lsrk","--release","--lean","--target=native64","--emit-abi","abi")
run("clang","-O3","-std=c11","-ffp-contract=off","-c","abi/pc.c","-o","pc.o")
if sys.argv[1:]==["bench"]:
    compile_rs("bench",True)
    samples=run("/usr/bin/time","-l",s/"bench")
    print(samples)
    Path("oracle/bench.txt").write_text(samples)
    sys.exit()
tests=game/"physics/core/tests"
from harvest import cases
cases(tests,s)
compile_rs("vectors")
result=run(s/"vectors")
vectors=[v for v in result.splitlines() if v.startswith("pc_")]
assert vectors
Path("oracle/shapes.lsrk").write_bytes((s/"shapes.lsrk").read_bytes())
Path("oracle/vectors.txt").write_text("\n".join(vectors)+"\n")
e["vectors"]=len(vectors)
from collections import Counter
e["by_function"]=dict(Counter(v.split('(')[0] for v in vectors))
def make_suite(rows):
    suite=(s/"shapes.lsrk").read_text()+Path("oracle/replay.lsrk").read_text()
    for i,v in enumerate(rows):
        suite+=f"\npub fn test_pc_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn {v}\n"
    suite+="\n@export_abi\npub fn pc_replay() -> u32:\n\tfacets no_gc, fuel\n"
    for i in range(len(rows)):suite+=f"\tif not test_pc_{i}(): return {i+1}\n"
    return suite+"\treturn 0\n"
def test(code,rows,negative=False):
    program=code+"\n"+make_suite(rows)
    if negative: program=reachable(program,["test_pc_"+str(i)+"()" for i in range(len(rows))])
    (s/"suite.lsrk").write_text(program)
    r=run(laser,"test","suite.lsrk","--target=native64","--json",negative=negative)
    try:return json.loads(r)
    except ValueError:print(r[:800]);raise
r=test(body,vectors)
assert r["passed"]==len(vectors),r
e["three_arm_passed"]=r["passed"]
print(r,flush=True)
run(laser,"build","suite.lsrk","--target=wasm32","--release","--lean","--wasm-ld-arg","-z","--wasm-ld-arg","stack-size=1048576","-o","suite.wasm")
run("node",here/"oracle/wasm.mjs")
e["wasm_passed"]=len(vectors)
e["mutations"]=[]
for line in Path("oracle/mutations.tsv").read_text().splitlines():
    before,after,ops=line.split("\t")
    assert before in body,before
    rows=[v for v in vectors if any(v.startswith(f"pc_vector(op: {op},") or v.startswith(f"pc_{op}(") for op in ops.split())]
    assert rows,ops
    prefix,own=body.split("record PcSoftCoeffs:",1)
    assert before in own,before
    r=test(prefix+"record PcSoftCoeffs:"+own.replace(before,after,1),rows,True)
    assert r.get("failed",0)>0,(before,str(r)[:300])
    e["mutations"].append([before,after,ops,r["failed"]])
    print("rejected",before,flush=True)
(s/"suite.lsrk").write_text(body+"\n"+make_suite(vectors))
run("python3",here/"oracle/traces.py")
Path("oracle/hashes.json").write_bytes((s/"stock.json").read_bytes())
integration=run("python3",here/"oracle/integration.py")
e["integration"]=json.loads(integration.splitlines()[-1])
print(e["integration"]["passed"])
assert e["integration"]["passed"]["core"]==e["stock_core_passed"]
assert e["integration"]["steps"]=={"2d":600,"3d":600}
assert e["laser"]==compiler_pin()
print(len(vectors),"vectors,",len(e["mutations"]),"mutants rejected")
Path("evidence.json").write_text(json.dumps(e,indent=2)+"\n")
for tier,result in e['integration']['saved_comparison'].items():
    print('durable_save',tier,'passed/failed/ignored',result['stock']['totals'],'on each side')
subprocess.run(["python3",here/"oracle/audit.py"],check=True)
from record import record
record(e)
assert e["laser"]==compiler_pin()
Path("evidence.json").write_text(json.dumps(e,indent=2)+"\n")
if sys.argv[1:]==["extended"]:
    status=0
    for script in ("extended","supplement","fixtures","observed","drawn"):
        result=subprocess.run(["python3",here/("oracle/"+script+".py")])
        status|=result.returncode
    from combined import collect
    collect()
    sys.exit(status)

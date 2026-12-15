from pathlib import Path
import hashlib, json, os, platform, re, subprocess, sys, tempfile
root=Path(os.environ["LANE_ROOT"])
pin=Path(os.environ["KPORT"])
rust=root/"rust/sdui/server"
work=Path(tempfile.mkdtemp(dir=root/"scratch"))
laser=os.environ["LASER"]
evidence=dict(exact3=(pin/"exact3-pin").read_text().strip(),compiler=(pin/"compiler-pin").read_text().strip(),
              host=platform.platform(),commands=[],rung1={},rung2={},rung3=dict(dependents=0,passed=0))
def run(*args,negative=False):
    args=list(map(str,args))
    cmd=" ".join(args).replace(str(work),"$WORK").replace(str(root),"$LANE_ROOT").replace(laser,"$LASER")
    evidence["commands"].append(cmd)
    p=subprocess.run(args,text=True,capture_output=True)
    if (p.returncode==0)==negative:
        print(cmd,p.stdout[-1500:],p.stderr[-2000:])
        raise RuntimeError("unexpected exit "+str(p.returncode))
    return p.stdout

def rustc(name,*extra):
    run("rustc","--edition=2021","-O","-Cpanic=abort",f"oracle/{name}.rs",*deps,*extra,"-o",work/name)
    return run(work/name)

url=re.findall(r'validate_first_party_url\((".*?", (?:false|true))\)',(rust/"tests/first_party.rs").read_text())
(work/"url.rs").write_text("vec!["+','.join('('+s+')' for s in url)+"]")
os.environ["URL_CASES"]=str(work/"url.rs")
doc=(rust/"tests/math_and_diagram.rs").read_text()
def section(a,b): return doc[doc.index(a):doc.index(b,doc.index(a))]
(work/"diagram.rs").write_text("{"+section("let specs =", "for spec in &specs")+section("let too_many_nodes =","assert!(layout_diagram(&too_many_nodes)")+section("let too_many_edges =","assert!(layout_diagram(&too_many_edges)")+"let mut v=specs.to_vec();v.extend([too_many_nodes,too_many_edges]);v}")
os.environ["DIAGRAM_CASES"]=str(work/"diagram.rs")
artifacts=run("cargo","build","--manifest-path",rust/"Cargo.toml","--offline","--locked","--release","--message-format=json")
deps=[]
for item in map(json.loads,artifacts.splitlines()):
    for path in item.get("filenames",[]):
        if path.endswith(".rlib"):
            flag="-Ldependency="+str(Path(path).parent)
            if flag not in deps: deps.append(flag)
            if item["target"]["name"] in ["exact_sdui_server","exact_sdui_wire","serde_json","exact_vector"]:
                deps+=["--extern",item["target"]["name"]+"="+path]
vectors=rustc("vectors")
saved=Path("oracle/vectors.txt")
if "record" in sys.argv: saved.write_text(vectors)
assert saved.read_text()==vectors, "reference drift"
src=work/"server.lsrk"
modules=Path("order").read_text().split()
def join():
    return "\n".join(Path(m+".lsrk").read_text() for m in modules)
src.write_text(join())
abi=work/"abi"
run(laser,"build",src,"--release","--lean","--emit-abi",abi,"--static-lib",abi/"libss.a")
if "bench" in sys.argv:
    os.environ["BINDINGS"]=str(abi/"server.rs")
    samples=rustc("bench","-Lnative="+str(abi),"-lstatic=ss")
    print(samples,end="")
    Path("oracle/bench.csv").write_text(samples)
    rss={}
    for arm in ["k","rust"]:
        run("/usr/bin/time","-f","%M","-o",work/"rss",work/"bench",arm)
        rss[arm]=int((work/"rss").read_text())
    print("process peak KiB",rss)
    Path("oracle/memory.json").write_text(json.dumps(rss)+"\n")
    sys.exit()
for target in ["native64","wasm32"]:
    v=json.loads(run(laser,"verify",src,"--lean","--target="+target,"--json"))
    assert v["ok"] and v["lean_certify_ok"]
    a=v["lean_approved_sites"]
    evidence["rung1"][target]=dict(approved=a,residual=v["lean_total_sites"]-a)
print(evidence["rung1"],flush=True)
replay=work/"replay.lsrk"
replay.write_text(join()+"\n"+Path("oracle/replay.lsrk").read_text()+"\n"+vectors)
v=json.loads(run(laser,"test",replay,"--json"))
assert v["ok"] and v["passed"]==join().count("pub fn test_")+vectors.count("pub fn test_ss_")
assert set(v["arms"])=={"native-o3","native-asan-ubsan","pilot"}
r=evidence["rung2"]
r.update(passed=v["passed"],arms=v["arms"],vectors_sha256=hashlib.sha256(vectors.encode()).hexdigest(),mutations=[])
print(v["passed"],v["arms"],flush=True)
run(laser,"build",replay,"--release","--lean","--target=wasm32","--wasm-ld-arg","-z","--wasm-ld-arg","stack-size=1048576","-o",work/"tests.wasm")
r["wasm"]=int(run("node","oracle/wasm.js",work/"tests.wasm").split()[-1])
assert r["wasm"]==vectors.count("pub fn test_ss_")
for line in Path("oracle/mutations.tsv").read_text().splitlines():
    m,old,new=line.split("\t")
    raw=Path(m+".lsrk").read_text()
    assert old in raw
    mutant=work/("mut"+str(len(r["mutations"]))+".lsrk")
    mutant.write_text(replay.read_text().replace(raw,raw.replace(old,new,1),1))
    result=json.loads(run(laser,"test",mutant,"--json",negative=True))
    assert result["failed"]
    r["mutations"].append([m,old,new,result["failed"]])
    print(m,old,result["failed"],flush=True)
Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")

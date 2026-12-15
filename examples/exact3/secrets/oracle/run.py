from pathlib import Path
import re
from adapter.overlay import prepare
import hashlib, json, os, platform, shlex, subprocess as sp, sys

lane = Path(os.environ["LANE_ROOT"])
rust = lane / "rust"
work = lane / "scratch"
laser = os.environ["LASER"]
pin = Path(os.environ["KPORT"]) / "compiler-pin"
bench = sys.argv[1:] == ["bench"]
report = dict(rust_pin="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
              compiler_pin=pin.read_text().strip(), host=platform.platform(), entry="./check.sh",
              rung1={}, rung2={}, rung3={"status":"pending"})
evidence = Path("evidence.json")
commands = report["rung1"]["commands"] = []

def run(*args, cwd=None, reject=False, env=None):
    cmd = shlex.join([str(a) for a in args]).replace(laser,"$LASER").replace(str(lane),"$LANE_ROOT")
    if cwd: cmd = "(cd " + str(cwd).replace(str(lane),"$LANE_ROOT") + " && " + cmd + ")"
    commands.append(cmd)
    p = sp.run(args,cwd=cwd,env=env,stdout=sp.PIPE,stderr=sp.STDOUT,text=True)
    if bool(p.returncode) != reject:
        raise RuntimeError(cmd+"\n"+p.stdout)
    return p.stdout

def verify(src, target):
    v=json.loads(run(laser,"verify",src,"--target="+target,"--lean","--json"))
    assert v["ok"] and v["lean_certify_ok"]
    a=v["lean_approved_sites"]
    return dict(approved=a,residual=v["lean_total_sites"]-a)

def test():
    global commands
    src=work/"sec.lsrk"
    base=["vendor/grants/text","lib"]
    desktop=base+["vendor/grants/sha256","desktop"]
    files=base+["vendor/grants/sha256","vendor/grants/codec","file","directory","oauth"]
    slots=desktop+["vendor/grants/codec","oauth","fields","slot","journal"]
    parts=slots+["error","android","file","directory"]
    body="\n".join(Path(f+".lsrk").read_text() for f in parts)
    src.write_text(body)
    report["rung1"]["sha256"]=hashlib.sha256(body.encode()).hexdigest()
    for target in ["native64","wasm32"]:
        report["rung1"][target]=verify(src,target)
    run(laser,"build",src,"--target=native64","--lean","--release","--emit-abi",work/"native",
        "--static-lib",work/"libsec.a")
    commands=report["rung2"]["commands"]=[]
    run("cargo","build","--manifest-path",Path("oracle/Cargo.toml").resolve(),
        "--offline","--locked","--release","--bin","vectors",cwd=rust)
    if bench:
        env=dict(os.environ, BINDING=str(work/"native/sec.rs"))
        run("cargo","rustc","--manifest-path",Path("oracle/Cargo.toml").resolve(),
            "--offline","--locked","--release","--bin","pairs","--",
            "-Lnative="+str(work),"-lstatic=sec",cwd=rust,env=env)
        print("pair,rust_ns,k_ns,checksum")
        print(run("/usr/bin/time","-f","peak_combined_rss_kib=%M",work/"target/release/pairs"),end="")
        return
    replay("errors",base+["error"])
    replay("slot",slots)
    replay("files",files)
    replay("android",base+["android"])
    replay("desktop",desktop)
    replay("names",base)
    commands=report["rung1"]["commands"]
    owner=work/"records.lsrk"
    owner.write_text(join(["types","memory","owner"]))
    report["rung1"]["owner_sha256"]=hashlib.sha256(owner.read_bytes()).hexdigest()
    report["rung1"]["owner"]=verify(owner,"native64")
    run(laser,"build",owner,"--owner","SecRecords","--lean","--release","--emit-abi",work/"native",
        "--static-lib",work/"librecords.a")
    replay("memory",["vendor/grants/text","types","lib","memory"],hosted=True)
    arms=[v for v in report["rung2"].values() if isinstance(v,dict)]
    report["totals"]=dict(vectors=sum(x["vectors"] for x in arms),
        tests=sum(x["tests"] for x in arms),wasm=sum(x.get("wasm32",0) for x in arms),
        rejected=sum(len(x["rejected"]) for x in arms))
    assert report["totals"]["rejected"]==len(Path("oracle/mutations.tsv").read_text().splitlines())
    integration()
    assert pin.read_text().strip()==report["compiler_pin"]


def join(parts):
    return "\n".join(Path(f+".lsrk").read_text() for f in parts)


def replay(name,parts,hosted=False):
    global commands
    info=report["rung2"][name]={}
    commands=info["commands"]=[]
    vectors=run(work/"target/release/vectors",rust/"secrets",name)
    stored=Path("oracle/"+name+"_vectors.lsrk")
    (work/stored.name).write_text(vectors)
    assert stored.read_text()==vectors, f"Rust vectors changed for {name}"
    info["sha256"]=hashlib.sha256(vectors.encode()).hexdigest()
    cases=Path("oracle/"+name+"_cases.lsrk")
    tests=cases.read_text() if cases.exists() else ""
    body=join(parts)
    src=work/(name+"_test.lsrk")
    src.write_text(body+"\n"+tests+"\n"+vectors)
    count=vectors.count("pub fn test_sec_")
    v=json.loads(run(laser,"test",src,"--json"))
    assert count>0 and v["ok"] and v["passed"]==count+tests.count("pub fn test_sec_")
    assert set(v["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    info.update(vectors=count,tests=v["passed"],arms=v["arms"],rejected=[])
    print(name,"passed on three arms", v["passed"],flush=True)
    for line in Path("oracle/mutations.tsv").read_text().splitlines():
        group,module,old,new=line.split("\t")
        if group!=name:continue
        assert old in Path(module+".lsrk").read_text() and body.count(old)==1, old
        mut=work/"mut.lsrk"
        mut.write_text(body.replace(old,new,1)+"\n"+tests+"\n"+vectors)
        result=json.loads(run(laser,"test",mut,"--json",reject=True))
        assert result["failed"]>0
        info["rejected"].append([module,old,new,result["failed"]])
    wasm=work/(name+".wasm")
    args=[laser,"build",src,"--target=wasm32","--lean","--release","-o",wasm]
    if hosted:
        failure=run(*args,reject=True)
        assert "LaserArena" in failure
        info["wasm_blocked"]=failure.splitlines()[:3]
        result=run(laser,"test","oracle/limit.lsrk",reject=True)
        assert "FAIL test_sec_limit" in result
        info["budget_disagreement"]=result.splitlines()[0]
    else:
        run(*args)
        n=int(run("node","oracle/wasm.js",wasm).split()[-1])
        assert n==v["passed"]
        info["wasm32"]=n


def integration():
    global commands
    commands=report["rung3"]["commands"]=[]
    root=prepare(rust,work)
    probe=root/"secrets/tests/sec_publication.rs"
    assert not (rust/"secrets/tests/sec_publication.rs").exists()
    probe.unlink(missing_ok=True)
    env=dict(os.environ,RECORDS_RS=str(work/"native/records.rs"),SECRETS_RS=str(work/"native/sec.rs"))
    run("cargo","check","--offline","--locked","-p","exact-secrets","--target","wasm32-unknown-unknown",cwd=rust)
    report["rung3"]["rust_wasm_check"]=True
    args=["cargo","test","--offline","--locked","-p","exact-secrets","-p","exact-pkg-local-auth",
          "--features","desktop","--","--test-threads=2"]
    reference=None
    for label,tree in [("original",rust),("adapted",root)]:
        output=run(*args,cwd=tree,env=env if tree==root else None)
        (work/(label+".log")).write_text(output)
        passed=sorted(re.findall(r"^test (.*?) [.]{3} ok$",output,re.M))
        counts=[int(n) for n in re.findall(r"test result: ok[.] (\d+) passed",output)]
        assert len(passed)==sum(counts) and sorted(counts)==[0,0,3,3,83],counts
        if reference is None:
            reference=passed
        else:
            assert passed==reference, "test inventory changed"
        report["rung3"][label]=dict(exact_secrets=86,exact_pkg_local_auth=3,
             names_sha256=hashlib.sha256("\n".join(passed).encode()).hexdigest())
        print(label,counts,flush=True)
    try:
        probe.write_bytes(Path("oracle/publication.rs").read_bytes())
        output=run("cargo","test","--offline","--locked","-p","exact-secrets",
            "--features","desktop","--test","sec_publication",cwd=root,env=env)
        assert "test publication ... ok" in output
        report["rung3"]["additional_publication_probe"]="original emitter and adapted test passed"
    finally:
        probe.unlink(missing_ok=True)
    report["rung3"]["matched_cases"]=len(reference)
    report["rung3"]["case_names"]=reference
    report["rung3"]["status"]="Linux partial overlay"

try:
    test()
except Exception as e:
    report["failure"]=str(e)
    raise
finally:
    if not bench: evidence.write_text(json.dumps(report,indent=2)+"\n")

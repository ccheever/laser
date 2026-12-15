from pathlib import Path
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
    parts=["vendor/grants/text","lib"]
    body="\n".join(Path(f+".lsrk").read_text() for f in parts)
    src.write_text(body)
    report["rung1"]["sha256"]=hashlib.sha256(body.encode()).hexdigest()
    for target in ["native64","wasm32"]:
        report["rung1"][target]=verify(src,target)
    run(laser,"build",src,"--target=native64","--lean","--release","--emit-abi",work/"native",
        "--static-lib",work/"libsec.a")
    commands=report["rung2"]["commands"]=[]
    run("cargo","build","--manifest-path",Path("oracle/Cargo.toml").resolve(),
        "--offline","--locked","--release",cwd=rust)
    vectors=run(work/"target/release/vectors",rust/"secrets")
    replay=work/"replay.lsrk"
    replay.write_text(body+"\n"+vectors)
    count=vectors.count("pub fn test_sec_")
    v=json.loads(run(laser,"test",replay,"--json"))
    assert count>0 and v["ok"] and v["passed"]==count
    assert set(v["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    report["rung2"].update(vectors=count,arms=v["arms"],rejected=[])
    print("Passed on three arms", count,flush=True)
    for line in Path("oracle/mutations.tsv").read_text().splitlines():
        module,old,new=line.split("\t")
        assert old in Path(module+".lsrk").read_text() and body.count(old)==1, old
        mut=work/"mut.lsrk"
        mut.write_text(body.replace(old,new,1)+"\n"+vectors)
        result=json.loads(run(laser,"test",mut,"--json",reject=True))
        assert result["failed"]>0
        report["rung2"]["rejected"].append([module,old,new,result["failed"]])
    wasm=work/"sec.wasm"
    run(laser,"build",replay,"--target=wasm32","--lean","--release","-o",wasm)
    n=int(run("node","oracle/wasm.js",wasm).split()[-1])
    assert n==count
    report["rung2"]["wasm32"]=n
    Path("oracle/vectors.lsrk").write_text(vectors)
    assert pin.read_text().strip()==report["compiler_pin"]

try:
    test()
except Exception as e:
    report["failure"]=str(e)
    raise
finally:
    if not bench: evidence.write_text(json.dumps(report,indent=2)+"\n")

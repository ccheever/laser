import hashlib
import json
import os
import platform
import shlex
import shutil
import subprocess
import sys
from pathlib import Path

from render import replay
from scalar import scalar
sys.path.append("../oracle")
from replay_result import complete

target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
dest = target/("host_portable" if set(sys.argv[1:]) & {"differential","k-only","portable","replay"} else "host_k")
dest.mkdir(exist_ok=True)
laser = os.environ["LASER"]
mode = sys.argv[1] if len(sys.argv)>1 else "all"
report = dict(host=platform.platform(), compiler_pin=os.environ["K_PIN"],
              rust_pin=os.environ["EXACT3_PIN"], rung1={}, rung2={})
phase = report["rung1"]


def run(*cmd, cwd=None, reject=False, env=None):
    line = shlex.join(list(map(str,cmd))).replace(laser,"$LASER").replace(str(target),"$TARGET")
    if "dependency=" in line:
        line=line.split("src/lib.rs ")[0]+"src/lib.rs $CARGO_TEST_DEPS -o "+line.rsplit(" -o ",1)[1]
    phase.setdefault("commands",[]).append(line)
    p = subprocess.run(cmd,cwd=cwd,env=env,text=True,capture_output=True)
    if p.returncode != int(reject):
        print(line, (p.stdout+p.stderr)[-2400:], flush=True)
        raise RuntimeError(line)
    return p.stdout


def test(path, reject=False):
    result = complete(json.loads(run(laser,"test",path,"--json",reject=reject)),path)
    assert set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    assert not result["fuel_exhausted"] and result["ok"]!=reject
    return result


def main():
    global phase
    if mode not in ("k-only","replay"):
        report["rustc"] = run("rustc","--version").strip()
        actual = scalar(dest,run)
        if mode=="collect":
            Path("oracle/lookup.txt").write_text(actual)
            return
        assert Path("oracle/lookup.txt").read_text()==actual
    shutil.copyfile("../types.lsrk",dest/"types.lsrk")
    from stage import stage
    source = stage(dest,report)
    impl = dest/"session.lsrk"
    impl.write_text(source)
    if mode!="replay":
        for arch in ("native64","wasm32"):
            v = json.loads(run(laser,"verify",impl,"--lean","--target="+arch,"--json"))
            assert v["ok"] and v["lean_certify_ok"],v
            n = v["lean_approved_sites"]
            phase[arch] = dict(approved=n,residual=v["lean_total_sites"]-n)
        run(laser,"build",impl,"--lean","--release","--emit-abi",dest,"--static-lib",dest/"libsession.a")
        run(laser,"build",impl,"--lean","--release","--target=wasm32","-o",dest/"session.wasm")
    if mode=="bench":
        raw = scalar(dest,run,True)
        print(raw)
        report["workload"]="100000 searches over 64 edits. 2 warmups, 11 rotated samples. Rust, K, Rust control in ns, checksum. Row storage bytes exclude payloads."
        report["samples"]=raw.splitlines()
        Path("bench.json").write_text(json.dumps(report,indent=2)+"\n")
        return
    phase = report["rung2"]
    tests = replay()
    path = dest/"replay.lsrk"
    path.write_text(source+"\n"+tests)
    result = test(path)
    n = result["passed"]
    assert n==tests.count("pub fn test_")
    print(n,"passes on",result["arms"],flush=True)
    if mode=="replay":
        return
    run(laser,"build",path,"--lean","--release","--target=wasm32","-o",dest/"replay.wasm")
    assert int(run("node","../checks/oracle/wasm.js",dest/"replay.wasm"))==n
    phase.update(passed=n, arms=result["arms"], wasm=n,
                 lookup_vectors=Path("oracle/lookup.txt").read_text().count("lookup "),
                 sha256=hashlib.sha256(path.read_bytes()).hexdigest())
    if mode=="k-only":
        return
    if mode=="portable":
        Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
        return
    from scalar import generated
    from sweep_inputs import cached
    phase["sweeps"]=cached()
    phase["generated"]=generated(dest,run)
    print("Generated comparisons",phase["generated"],flush=True)
    phase["rejected"]=[]
    for i,row in enumerate(Path("oracle/seeds.tsv").read_text().splitlines()):
        old,new=row.split("\t")
        assert source.count(old)==1,old
        path=dest/f"mutation_{i}.lsrk"
        path.write_text(source.replace(old,new)+"\n"+tests)
        result=test(path,True)
        assert result["failed"]
        phase["rejected"].append(dict(change=row,failures=result["failed"]))
        print("rejected",old,flush=True)
    save()
    if mode=="differential":
        return
    from live import live
    phase=report["rung3"]={"archive_sha256":hashlib.sha256((dest/"libsession.a").read_bytes()).hexdigest()}
    live(target,dest,run,phase,save,["clean","stock","linked","probe","packages","faults"])
    print("Stock comparison",phase["failure_comparison"],flush=True)
    print("Binding controls",phase["refused"],flush=True)
    if not phase["matches_stock"]:
        raise SystemExit("Package results differ or a suite did not run. See evidence.json.")
    if not phase["passed"]:
        print("Stock failures reproduced. Integration remains blocked.",flush=True)


def save():
    Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")


if __name__=="__main__":
    main()

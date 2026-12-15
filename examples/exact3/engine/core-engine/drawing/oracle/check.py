"""Drawing differential, with all generated sources in the Cargo scratch area."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys

root = Path.cwd()
work = Path(os.environ["TMPDIR"])
rust = Path(os.environ["RUST_TREE"])
laser = os.environ["LASER"]
abi = work / "abi"
source = work / "drawing.lsrk"
report = dict(exact3=os.environ["EXACT3_PIN"], compiler=os.environ["K_PIN"],
              host=platform.platform(), rustflags=os.environ["RUSTFLAGS"], rungs={})
mode = sys.argv[1] if len(sys.argv)>1 else "check"
features = ["--features","canvas-draw,development"]


def run(cmd, cwd=root, fail=False):
    p = subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if (p.returncode != 0) != fail:
        print(p.stdout[-3000:], file=sys.stderr)
        raise RuntimeError(f"{cmd[:3]} returned {p.returncode}")
    return p.stdout


def capture():
    cmd = ["cargo","test","--no-run","--offline","--locked","-p","exact-core-engine",
           *features,"--lib","--test","motion_press_keyframes","--message-format=json"]
    messages = run(cmd,rust)
    libs = {}
    paths = set()
    for line in messages.splitlines():
        if not line.startswith("{"):
            continue
        row = json.loads(line)
        if row["reason"] == "compiler-artifact":
            for file in row["filenames"]:
                paths.add(Path(file).parent)
                if file.endswith(".rlib"):
                    libs[row["target"]["name"]] = Path(file)
    args = ["rustc","--edition=2021",*os.environ["RUSTFLAGS"].split(),"-Awarnings"]
    for path in sorted(paths):
        args += ["-L",str(path)]
    for name in ["exact_plan","exact_core_engine","exact_engine_api","exact_scene",
                 "contract","exact_core_plan","exact_canvas"]:
        args += ["--extern", f"{name}={libs[name]}"]
    exe = work / "capture"
    run([*args,"oracle/capture.rs","-o",exe])
    result = run([exe])
    if mode == "capture":
        Path("oracle/vectors.txt").write_text(result)
    if result != Path("oracle/vectors.txt").read_text():
        (work/"observed.txt").write_text(result)
        raise ValueError("stock oracle differs from committed vectors")
    report["rungs"][2].update(harvest=" ".join(cmd), vectors=len(result.splitlines()))


def build():
    report["rustc"] = run(["rustc","--version"],rust).strip()
    assert report["rustc"].startswith("rustc 1.100.1 ")
    report["sha256"] = hashlib.sha256(Path(laser).read_bytes()).hexdigest()
    report["source"] = hashlib.sha256(source.read_bytes()).hexdigest()
    for arch in ("native64","wasm32"):
        flags = ["--lean","--target="+arch]
        data = json.loads(run([laser,"verify",source,*flags,"--json"]))
        assert data["lean_certify_ok"] and data["ok"]
        approved = data["lean_approved_sites"]
        more = ["--emit-abi",abi,"--static-lib",abi/"libdrawing.a"] if arch=="native64" else ["-o",work/"drawing.wasm"]
        run([laser,"build",source,*flags,"--release",*more])
        report["rungs"].setdefault(1,{})[arch] = dict(
            commands=["laser verify drawing.lsrk --json "+" ".join(flags),
                      "laser build drawing.lsrk --release "+" ".join(flags+list(map(lambda x:str(x).replace(str(work)+"/",""),more)))],
            approved=approved, residual=data["lean_total_sites"]-approved)
    assert report["compiler"][:12] in (abi/"drawing.rs").read_text().splitlines()[0]


def replay():
    lines = []
    for i, line in enumerate(Path("oracle/vectors.txt").read_text().splitlines()):
        op,*fields = line.split()
        lines.append(f"pub fn test_ce_drawing_{op}_{i}() -> bool:")
        if op == "select":
            n,answer,*ids = fields
            lines += ["\tvar s: FixedArray[u32, 1]=fixed_new()",
                      "\tvar d: FixedArray[u32, 8]=fixed_new()"]
            for j, v in enumerate(ids):
                lines.append(f"\td[{j}]={v}")
            lines.append(f"\treturn ce_requires_draws(surfaces: s.as_slice().take({n}), drawers: d.as_slice().take({len(ids)}))=={answer}")
        else:
            assert op=="new"
            inc,boot,hit,bits,answer = fields
            lines.append(f"\treturn ce_core_drawing_new(session: 1, incarnation: {inc}, open: {boot}, selected: {hit}, scale: {bits})=={answer}")
    return "\n".join(lines)+"\n"


def test():
    body = source.read_text()+"\n"+replay()
    driver = work/"replay.lsrk"
    driver.write_text(body)
    output = run([laser,"test",driver])
    print(output[-400:],flush=True)
    report["rungs"][2].update(command="laser test replay.lsrk", passed=int(re.search(r"(\d+)/\d+ passed",output)[1]))
    if mode=="test":
        return
    faults = [("surfaces[i]==drawers[j]", "surfaces[i]!=drawers[j]"),("scale==0","scale==1")]
    for old,new in faults:
        assert body.count(old)==1
        driver.write_text(body.replace(old,new))
        out = run([laser,"test",driver],fail=True)
        assert "FAIL test_ce_" in out and "3-arm parity" in out, out[-500:]
    report["rungs"][2]["refused"] = faults
    driver.write_text(body)


def bench():
    import resource
    exe = work/"bench"
    (work/"bench.rs").write_text((abi/"drawing.rs").read_text()+"\n"+Path("oracle/bench.rs").read_text())
    run(["rustc","--edition=2021","-O",work/"bench.rs","-L",abi,"-lstatic=drawing","-o",exe])
    print("interned drawer selection, 20000 calls, 32 surfaces, 16 drawers")
    print("pair,rust_ns,k_ns")
    proc = subprocess.Popen([exe], stdout=subprocess.PIPE, text=True)
    pid, status, usage = os.wait4(proc.pid,0)
    proc.returncode = os.waitstatus_to_exitcode(status)
    assert proc.returncode==0
    print(proc.stdout.read().strip())
    print("combined peak ru_maxrss",usage.ru_maxrss,"input bytes",48*4)


def main():
    source.write_text("\n".join(Path(p).read_text() for p in Path("join.list").read_text().splitlines()))
    report["rungs"][2] = {}
    if mode!="test":
        build()
        if mode=="bench": return bench()
        capture()
    test()
    if mode!="test":
        Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")


if __name__=="__main__":
    main()

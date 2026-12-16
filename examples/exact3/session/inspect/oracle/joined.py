"""Test only this group's cases in the production session module on both targets."""
import csv
import json
import os
from pathlib import Path
import shlex
import subprocess
import sys
import tempfile
from render import replay

here = Path.cwd()
tests = replay()
os.chdir(here.parent)
sys.path.insert(0, str(Path("oracle").resolve()))
from combined import assemble

laser = os.environ["LASER"]
target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
with open("GROUPS.tsv") as table:
    groups = [Path(row["group"]) for row in csv.DictReader(table, delimiter="\t")]
names = [d.name for d in groups if (d/"sources.order").exists() or any(d.glob("*.lsrk"))]
subset = len(sys.argv)>1 and sys.argv[1]=="providers"
if subset:
    names=[g for g in names if g in ("checks","archive","sources","waits","carriers","transport","jobs","editing","selection","inspect")]
    assert {"transport","selection","inspect"}.issubset(names)
report = dict(groups=names, compiler_pin=os.environ["K_PIN"], commands=[])
with tempfile.TemporaryDirectory(dir=target) as tmp:
    dest = Path(tmp)
    def run(*args):
        cmd = shlex.join(map(str,args)).replace(laser,"$LASER").replace(str(here),"$GROUP")
        report["commands"].append(cmd)
        print(cmd, flush=True)
        return subprocess.check_output(args, cwd=dest, text=True, env={**os.environ,"TMPDIR":tmp})
    assemble(names,dest,report)
    assert "git="+report["compiler_pin"] in run(laser,"--version")
    for arch in ("native64","wasm32"):
        v=json.loads(run(laser,"verify","session.lsrk","--target="+arch,"--lean","--json"))
        assert v["ok"] and v["lean_certify_ok"]
        n=v["lean_approved_sites"]
        report[arch]=dict(approved=n,residual=v["lean_total_sites"]-n)
    run(laser,"build","session.lsrk","--lean","--release","--emit-abi",".","--static-lib","libsession.a")
    run(laser,"build","session.lsrk","--lean","--release","--target=wasm32","-o","session.wasm")
    (dest/"suite.lsrk").write_text((dest/"session.lsrk").read_text()+"\n"+tests)
    r=json.loads(run(laser,"test","suite.lsrk","--pilot-fuel","300000000","--json"))
    assert r["ok"] and r["passed"]==tests.count("pub fn test_")
    assert set(r["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    assert [entry["status"] for entry in r["entries"]]==["complete"]
    run(laser,"build","suite.lsrk","--lean","--release","--target=wasm32","-o","suite.wasm")
    number=int(run("node",here/"oracle/wasm.js","suite.wasm"))
    assert number==r["passed"]
    report.update(arms=r["arms"],inspect_cases=r["passed"],inspect_wasm=number)
    print(report["groups"],number,flush=True)
    del report["modules"]
    (here/("providers.json" if subset else "joined.json")).write_text(json.dumps(report,indent=2)+"\n")

"""Exercise the lead's assembler without writing to another group's directory."""
import json
import os
from pathlib import Path
import subprocess
import hashlib
import runpy
import shutil
import sys
import tempfile

os.chdir("..")
sys.path.insert(0,"oracle")
from combined import assemble

groups=[g for g in "checks archive sources waits carriers transport jobs editing selection history resident host_edits hosting origin driver inspect".split()
        if Path(g,"sources.order").exists() or list(Path(g).glob("*.lsrk"))]
if "--dependencies" in sys.argv:
    groups=["waits","carriers","jobs","editing","host_edits","hosting"]
report=dict(groups=groups, compiler_pin=os.environ["K_PIN"])
with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as td:
    root=Path(td)
    if "--dependencies" in sys.argv:
        # Use the exact transitive edit provider for host_edits/splice.
        # The default above still assembles the full editing group.
        session=Path.cwd()
        subset=root/"subset"
        subset.mkdir()
        for item in [*groups,"types.lsrk","shared"]:
            if item!="editing":
                (subset/item).symlink_to(session/item)
        (subset/"editing").mkdir()
        provider="editing/lines.lsrk"
        shutil.copyfile(provider,subset/provider)
        report["editing_subset"]=[provider]
        os.chdir(subset)
        try:
            assemble(groups,root,report)
        finally:
            os.chdir(session)
    else:
        assemble(groups,root,report)
    for target in ("native64","wasm32"):
        cmd=[os.environ["LASER"],"verify","session.lsrk","--lean","--target="+target,"--json"]
        p=subprocess.run(cmd,cwd=root,text=True,capture_output=True)
        if p.returncode:
            print((p.stdout+p.stderr)[-1600:])
            sys.exit(1)
        v=json.loads(p.stdout)
        assert v["ok"] and v["lean_certify_ok"]
        n=v["lean_approved_sites"]
        report[target]=dict(approved=n,residual=v["lean_total_sites"]-n)
        print(target,report[target],flush=True)
    if "--replay" in sys.argv:
        os.chdir("hosting")
        tests=runpy.run_path("oracle/render.py")["replay"]()
        source=(root/"session.lsrk").read_text()
        (root/"suite.lsrk").write_text(source+"\n"+tests)
        report["vectors"]=hashlib.sha256(tests.encode()).hexdigest()
        laser=os.environ["LASER"]
        def run(*cmd):
            report.setdefault("commands",[]).append(" ".join(cmd).replace(laser,"$LASER"))
            print(report["commands"][-1],flush=True)
            return subprocess.check_output(cmd,cwd=root,text=True)
        run(laser,"build","session.lsrk","--lean","--release","--emit-abi",".","--static-lib","libsession.a")
        run(laser,"build","session.lsrk","--lean","--release","--target=wasm32","-o","session.wasm")
        result=json.loads(run(laser,"test","suite.lsrk","--pilot-fuel","300000000","--json"))
        assert result["ok"] and [(e["path"],e["status"]) for e in result["entries"]]==[("suite.lsrk","complete")]
        assert set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
        assert result["passed"]==tests.count("pub fn test_")
        report.update(passed=result["passed"],arms=result["arms"])
        run(laser,"build","suite.lsrk","--lean","--release","--target=wasm32","-o","suite.wasm")
        shutil.copyfile("oracle/wasm.js",root/"wasm.js")
        report["wasm"]=int(run("node","wasm.js","suite.wasm"))
        assert report["wasm"]==result["passed"]
        print("Joined hosting replay",report["passed"],flush=True)
        os.chdir("..")
report.pop("modules")
Path("hosting/joined.json").write_text(json.dumps(report,indent=2)+"\n")

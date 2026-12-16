"""Call each published replay function against the same compiled session."""
import hashlib
import json
from replay_result import complete
import os
from pathlib import Path
import runpy
import shlex
import shutil
import subprocess
import tempfile
from combined import assemble


def cases(group):
    root=Path.cwd()
    env=os.environ.copy()
    try:
        os.chdir(group)
        if group in ("checks","sources","carriers","jobs","editing"):
            return runpy.run_path("oracle/render.py")["replay"]()
        if group=="archive":
            return "\n".join(Path("oracle",p+".lsrk").read_text() for p in ("trace","vectors","private","pool","bulk"))
        if group=="waits":
            render=runpy.run_path("oracle/check.py")["replay"]
            waiting=runpy.run_path("oracle/replay.py")["suite"]
            return "\n".join([*render(Path("oracle/revisions.tsv").read_text().splitlines()),
                *waiting(),Path("oracle/edges.lsrk").read_text()])
        raise ValueError(f"{group} has no joined vector renderer")
    finally:
        os.chdir(root)
        os.environ.clear()
        os.environ.update(env)


def replay(groups,full,incremental=False):
    report=dict(compiler_pin=os.environ["K_PIN"],cases={},commands=[])
    target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    laser=os.environ["LASER"]
    with tempfile.TemporaryDirectory(prefix="ses_suite_",dir=target) as scratch:
        dest=Path(scratch)
        def run(*cmd):
            report["commands"].append(shlex.join(cmd).replace(laser,"$LASER"))
            return subprocess.check_output(cmd,cwd=dest,text=True,env={**os.environ,"TMPDIR":scratch})
        assemble(groups,dest,report)
        # Large archive replay frames need a custom stack. Borrowed
        # arena consumers must use the default linker on this compiler.
        # Run both graphs, without changing either set of test bodies.
        subprocess.run(["./shared/check.sh",*([] if full else ["replay"])],check=True)
        shared=runpy.run_path("shared/check.py")["tests"](Path("shared"))
        report["cases"]["shared"]=shared.count("pub fn test_")
        if full:
            contract=json.loads(Path("shared/evidence.json").read_text())
            assert contract["compiler_pin"]==report["compiler_pin"]
            assert contract["passed"]==contract["wasm"]==report["cases"]["shared"]>0
            report["shared"]=hashlib.sha256(Path("shared/evidence.json").read_bytes()).hexdigest()
        suite=dest/"suite.lsrk"
        with suite.open("w") as out:
            out.write((dest/"session.lsrk").read_text())
            for name in groups:
                tests=cases(name)
                report["cases"][name]=tests.count("pub fn test_")
                assert report["cases"][name]>0,name
                out.write("\n"+tests+"\n")
        print("Joined replay",report["cases"],flush=True)
        report["replay_sha256"]=hashlib.sha256(suite.read_bytes()).hexdigest()
        previous=Path("suite.json")
        if incremental:
            from index import validated_suite
            build=json.loads(Path("joined.json").read_text())
            old=json.loads(previous.read_text())
            validated_suite(build,old)
            for key in ("compiler_pin","sha256","inputs","modules","replay_sha256"):
                if old[key]!=report[key]:
                    raise ValueError(f"{key} changed, run joined and k-only")
            if list(old["cases"].items())[1:]!=list(report["cases"].items())[1:]:
                raise ValueError("group tests changed")
            print("Reusing identical joined library and group replay",old["replay_sha256"])
            for key in ("commands","group_passed","arms","group_wasm"):
                report[key]=old[key]
        else:
            result=complete(json.loads(run(laser,"test",suite.name,"--pilot-fuel","300000000","--json")),"suite.lsrk")
            assert result["ok"] and not result["fuel_exhausted"]
            assert set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
            report.update(group_passed=result["passed"],arms=result["arms"])
            if full:
                shutil.copyfile("checks/oracle/wasm.js",dest/"wasm.js")
                run(laser,"build",suite.name,"--lean","--release","--target=wasm32",
                    "--wasm-ld-arg","-zstack-size=1048576","-o","suite.wasm")
                report["group_wasm"]=int(run("node","wasm.js","suite.wasm"))
        report["passed"]=report["group_passed"]+report["cases"]["shared"]
        assert report["passed"]==sum(report["cases"].values())
        print("Passed",report["passed"],report["arms"],flush=True)
        if full:
            assert set(contract["arms"])==set(report["arms"])
            report["wasm"]=report["group_wasm"]+contract["wasm"]
            assert report["wasm"]==report["passed"]
            print("Passed",report["wasm"],"wasm32",flush=True)
            previous.write_text(json.dumps(report,indent=2)+"\n")
        return report

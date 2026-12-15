"""Call each published replay function against the same compiled session."""
import json
import os
from pathlib import Path
import runpy
import shlex
import shutil
import subprocess
import tempfile
from combined import assemble, IMPORT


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


def replay(groups,full):
    report=dict(compiler_pin=os.environ["K_PIN"],cases={},commands=[])
    target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    laser=os.environ["LASER"]
    with tempfile.TemporaryDirectory(prefix="ses_suite_",dir=target) as scratch:
        dest=Path(scratch)
        def run(*cmd):
            report["commands"].append(shlex.join(cmd).replace(laser,"$LASER"))
            return subprocess.check_output(cmd,cwd=dest,text=True,env={**os.environ,"TMPDIR":scratch})
        assemble(groups,dest,report)
        suite=dest/"suite.lsrk"
        with suite.open("w") as out:
            source=(dest/"session.lsrk").read_text()
            api=runpy.run_path("shared/check.py")
            shared=api["tests"](Path("shared"))
            # The consumer needs every tested provider, while the
            # production module may import only operations it calls.
            files={f.name for f,_ in api["providers"](Path("shared"))}
            out.write(api["imports"](Path("shared"))+IMPORT.sub(
                lambda m:"" if m[1] in files else m[0],source))
            report["cases"]["shared"]=shared.count("pub fn test_")
            assert report["cases"]["shared"]>0
            out.write("\n"+shared+"\n")
            for name in groups:
                tests=cases(name)
                report["cases"][name]=tests.count("pub fn test_")
                assert report["cases"][name]>0,name
                out.write("\n"+tests+"\n")
        print("Joined replay",report["cases"],flush=True)
        result=json.loads(run(laser,"test",suite.name,"--pilot-fuel","300000000","--json"))
        assert result["ok"] and not result["fuel_exhausted"]
        assert result["passed"]==sum(report["cases"].values())
        assert set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
        report.update(passed=result["passed"],arms=result["arms"])
        print("Passed",result["passed"],result["arms"],flush=True)
        if full:
            shutil.copyfile("checks/oracle/wasm.js",dest/"wasm.js")
            run(laser,"build",suite.name,"--lean","--release","--target=wasm32",
                "--wasm-ld-arg","-zstack-size=1048576","-o","suite.wasm")
            report["wasm"]=int(run("node","wasm.js","suite.wasm"))
            assert report["wasm"]==result["passed"]
            shutil.copyfile("shared/probe.js",dest/"probe.js")
            run("node","probe.js","suite.wasm")
            print("Passed",report["wasm"],"wasm32",flush=True)
            Path("suite.json").write_text(json.dumps(report,indent=2)+"\n")
        return report

"""Exercise this group's vectors with the lead's provider graph in scratch."""
import json, os, sys, tempfile
from pathlib import Path
import run as harness
from render import replay

home = Path.cwd()
sys.path.insert(0, str(home.parent/"oracle"))
from combined import assemble


def main():
    cases = replay()+Path("oracle/links.lsrk").read_text()
    local_archive = """
pub fn test_ses_history_joined_archive() -> bool:
	var memory: FixedArray[u64,16970]=fixed_new()
	return ses_history_joined_archive(edit memory: memory.as_mut_slice())
"""
    groups = json.loads(Path("../joined.json").read_text())["groups"]
    if "history" not in groups:
        groups.append("history")
    providers = sys.argv[1:]==["providers"]
    if providers:
        groups=["archive","sources","history"]
    else:
        assert len(sys.argv)==1
    output = home / ("providers.json" if providers else "joined.json")
    report = harness.report["joined"] = dict(groups=groups)
    harness.phase = "joined"
    run, laser = harness.run, harness.laser
    with tempfile.TemporaryDirectory(dir=harness.work) as tmp:
        dest = Path(tmp)
        try:
            os.chdir(home.parent)
            assemble(groups, dest, report)
        except AssertionError as error:
            # Preserve the failed attempt separately from validated builds.
            report.update(ok=False, stage="assemble", error=str(error))
            output.with_suffix(".failure.json").write_text(json.dumps(harness.report,indent=2)+"\n")
            raise
        finally:
            os.chdir(home)
        report.pop("modules")
        for target in ("native64","wasm32"):
            data = json.loads(run(laser,"verify","session.lsrk","--lean","--target="+target,"--json",cwd=dest).stdout)
            assert data["ok"] and data["lean_certify_ok"]
            n=data["lean_approved_sites"]
            report[target]=dict(approved=n,residual=data["lean_total_sites"]-n)
        code=(dest/"session.lsrk").read_text()+cases
        (dest/"cases.lsrk").write_text(code+local_archive)
        result = json.loads(run(laser,"test","cases.lsrk","--pilot-fuel","300000000","--json",cwd=dest).stdout)
        assert result["ok"] and result["passed"]==1+cases.count("pub fn test_")>0
        assert set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
        assert result["entries"][0]["status"]=="complete"
        # Wasm defaults to a 64 KiB stack. Use the same test body
        # with a linear-memory loan in place of the native fixed array.
        (dest/"wasm.lsrk").write_text(code)
        run(laser,"build","wasm.lsrk","--lean","--release","--target=wasm32",
            "-o","cases.wasm",cwd=dest)
        (dest/"wasm.js").write_bytes(Path("oracle/wasm.js").read_bytes())
        n=int(run("node","wasm.js","cases.wasm",cwd=dest).stdout)
        assert n==result["passed"]
        report.update(arms=result["arms"],passed=n,wasm=n)
        print(groups,n,"history cases",flush=True)
    output.write_text(json.dumps(harness.report,indent=2)+"\n")


if __name__=="__main__":
    main()

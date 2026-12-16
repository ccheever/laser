"""Consume the syntax owner's tree and the session capture in one K call."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys


def cases(dest,name="attribute"):
    def test(source):
        result=subprocess.run([os.environ["LASER"],"test",source,"--json"],cwd=dest,
                              capture_output=True,text=True,env={**os.environ,"TMPDIR":str(dest)})
        stats=json.loads(result.stdout)
        assert stats["test_report_version"]==2 and not stats["entry_errors"]
        entry,=stats["entries"]
        assert entry["path"]==source and entry["status"]=="complete",entry
        return result.returncode,stats
    code,passed=test(name+"_test.lsrk")
    assert not code and passed["ok"] and not passed["fuel_exhausted"]
    assert passed["passed"]==3 and set(passed["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    code,bad=test(name+"_bad.lsrk")
    assert code and bad["failed"]==len(bad["failures"])=={"attribute":2,"declaration":1}[name] and not bad["passed"]
    for refusal in bad["failures"]:
        assert "ContractViolation" in refusal["pilot"]
        for arm in ("native-o3","native-asan-ubsan"):
            assert refusal[arm].endswith(" 4 0")
    return dict(passed=passed["passed"],arms=passed["arms"],refused=[r["test"] for r in bad["failures"]])


def check(dest,mode,run,name="attribute"):
    doc=Path("vendor/contract/syntax/shared/document.lsrk")
    assert doc.read_bytes()==Path("../../contract/syntax/shared/document.lsrk").read_bytes()
    good=name+"_test.lsrk"
    bad=name+"_bad.lsrk"
    sources=[doc,Path("../shared/source_files.lsrk"),Path(name+".lsrk"),Path("oracle",bad)]
    if name=="attribute":
        sources.append(Path("oracle",good))
    else:
        from declaration_fixture import document
        (dest/good).write_text(document())
        sources.extend([Path("oracle/declaration_fixture.py"),Path("oracle",good+".in")])
    for path in sources:
        shutil.copyfile(path,dest/path.name)
    result=cases(dest,name)
    result["inputs"]={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in sources}
    result["commands"]=["$LASER test "+entry+" --json" for entry in (good,bad)]
    if mode!="replay":
        for arch in ("native64","wasm32"):
            v=json.loads(run(os.environ["LASER"],"verify",dest/good,
                             "--lean","--target="+arch,"--json"))
            assert v["ok"] and v["lean_certify_ok"]
            n=v["lean_approved_sites"]
            result[arch]=dict(approved=n,residual=v["lean_total_sites"]-n)
        run(os.environ["LASER"],"build",dest/good,"--release","--lean",
            "--target=wasm32","-o",dest/(name+".wasm"))
        result["wasm"]=int(run("node","../checks/oracle/wasm.js",dest/(name+".wasm")))
        assert result["wasm"]==result["passed"]
    print("Contract",name,"lookups",result,flush=True)
    return result


if __name__=="__main__":
    print(cases(Path.cwd(),*sys.argv[1:]))

"""Consume the syntax owner's tree and the session capture in one K call."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess


def cases(dest):
    def test(source):
        result=subprocess.run([os.environ["LASER"],"test",source,"--json"],cwd=dest,
                              capture_output=True,text=True,env={**os.environ,"TMPDIR":str(dest)})
        stats=json.loads(result.stdout)
        assert stats["test_report_version"]==2 and not stats["entry_errors"]
        entry,=stats["entries"]
        assert entry["path"]==source and entry["status"]=="complete",entry
        return result.returncode,stats
    code,passed=test("attribute_test.lsrk")
    assert not code and passed["ok"] and not passed["fuel_exhausted"]
    assert passed["passed"]==3 and set(passed["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    code,bad=test("attribute_bad.lsrk")
    assert code and bad["failed"]==len(bad["failures"])==2 and not bad["passed"]
    for refusal in bad["failures"]:
        assert "ContractViolation" in refusal["pilot"]
        for arm in ("native-o3","native-asan-ubsan"):
            assert refusal[arm].endswith(" 4 0")
    return dict(passed=passed["passed"],arms=passed["arms"],refused=[r["test"] for r in bad["failures"]])


def check(dest,mode,run):
    doc=Path("vendor/contract/syntax/shared/document.lsrk")
    assert doc.read_bytes()==Path("../../contract/syntax/shared/document.lsrk").read_bytes()
    sources=[doc,Path("../shared/source_files.lsrk"),Path("attribute.lsrk"),
             Path("oracle/attribute_test.lsrk"),Path("oracle/attribute_bad.lsrk")]
    for path in sources:
        shutil.copyfile(path,dest/path.name)
    result=cases(dest)
    result["inputs"]={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in sources}
    result["commands"]=["$LASER test "+name+" --json" for name in ("attribute_test.lsrk","attribute_bad.lsrk")]
    if mode!="replay":
        for arch in ("native64","wasm32"):
            v=json.loads(run(os.environ["LASER"],"verify",dest/"attribute_test.lsrk",
                             "--lean","--target="+arch,"--json"))
            assert v["ok"] and v["lean_certify_ok"]
            n=v["lean_approved_sites"]
            result[arch]=dict(approved=n,residual=v["lean_total_sites"]-n)
        run(os.environ["LASER"],"build",dest/"attribute_test.lsrk","--release","--lean",
            "--target=wasm32","-o",dest/"attribute.wasm")
        result["wasm"]=int(run("node","../checks/oracle/wasm.js",dest/"attribute.wasm"))
        assert result["wasm"]==result["passed"]
    print("Contract attribute lookups",result,flush=True)
    return result


if __name__=="__main__":
    print(cases(Path.cwd()))

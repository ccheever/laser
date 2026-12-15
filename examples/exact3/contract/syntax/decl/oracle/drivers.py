"""Bound the process under test even if a fault stops cursor progress."""
from pathlib import Path
import os,subprocess
def run(exe,src,out,env=None):
    with open(src,"rb") as inputs,open(out,"wb") as result:
        subprocess.run(["./"+exe],stdin=inputs,stdout=result,check=True,timeout=300,env=env)
if __name__=="__main__":
    run("original","inputs.bin","expected")
    run("adapted","inputs.bin","actual")
    # Reproduce the reviewer's empty success inside a component, where
    # retrying the same member used to spin. Require a real comparison.
    Path("stall.bin").write_bytes(b'component A:\n  tool save reads "ok" = load\n')
    run("original","stall.bin","tool.expected")
    run("adapted","stall.bin","tool.skipped",dict(os.environ,CS_DECL_SKIP="tool",CS_DECL_TRACE="stall.trace"))
    expected=Path("tool.expected").read_bytes()
    actual=Path("tool.skipped").read_bytes()
    assert expected!=actual and b"invalid child progress" in actual,(expected,actual)
    print("Rejected tool success without progress")

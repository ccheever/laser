"""Verify the two compiler boundaries and eight missing-observation probes."""
from pathlib import Path
import shutil
import subprocess
import tempfile
import os
import sys

def main():
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as folder:
        os.environ["TMPDIR"]=folder
        import check
        for name in ("interactive","simulator"):
            src=Path("repro")/(name+".lsrk")
            shutil.copyfile(src,check.work/src.name)
            cmd=[check.laser,"build",src.name,"--lean","--release","--static-lib","lib"+name+".a","--emit-abi","abi"]
            run=subprocess.run(cmd,cwd=folder,capture_output=True,text=True)
            if name=="interactive":
                assert run.returncode and "function parameters require a private function" in run.stdout+run.stderr,run
            else:
                assert run.returncode==0,run
                assert "C only. No Rust ABI for retain_bundle." in (check.work/"abi/simulator.rs").read_text()
        cases=sorted(p for p in Path("repro").glob("*.lsrk") if p.stem not in ("interactive","simulator"))
        program=check.join()
        for name in ("fixtures","url","observations"):
            program+=Path("oracle",name+".lsrk").read_text()
        program+="\n".join(p.read_text() for p in cases)
        (check.work/"blocked.lsrk").write_text(program)
        log=check.run([check.laser,"test","blocked.lsrk","--pilot-fuel","200000000"],env=check.native)
        print(log[-300:])
        assert f'{program.count("pub fn test_")}/{program.count("pub fn test_")} passed' in log
        print(len(cases),"missing-observation probes and two ABI probes verified")

if __name__=="__main__":
    main()

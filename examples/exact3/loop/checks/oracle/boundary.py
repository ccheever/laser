"""The upper capacity boundary requires a 64-bit address space."""
from pathlib import Path
import os, subprocess, tempfile
import fault

def compare(d):
    subprocess.run(["cc","-Iabi",Path("oracle/boundary.c").resolve(),"libchecks.a",
                    "-lm","-o","boundary"],cwd=d,check=True)
    subprocess.run([d/"boundary"],cwd=d,check=True)
    return dict(cases=2,command="cc -Iabi boundary.c libchecks.a -lm -o boundary && ./boundary")

if __name__=="__main__":
    with tempfile.TemporaryDirectory() as folder:
        d=Path(folder)
        fault.probe(d)
        subprocess.run([os.environ["LASER"],"build","checks.lsrk","--release","--lean",
                        "--static-lib","libchecks.a","--emit-abi","abi"],cwd=d,check=True,
                        stdout=subprocess.DEVNULL)
        print(compare(d))

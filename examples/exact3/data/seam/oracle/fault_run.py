"""Compile and run a focused check for kmutate. The main check runs all three arms."""
from fault import focus
import os, re, resource, sys, subprocess, tempfile
from pathlib import Path

source, count, private = focus(sys.argv[1])
checks = re.findall(r"pub fn (test_seam_\d+)", source)
assert checks and count
source += "\npub fn seam_check() -> u32:\n"
for index, name in enumerate(checks,1):
    source += f"\tif not {name}(): return {index}\n"
source += "\treturn 0\n"
with tempfile.TemporaryDirectory() as d:
    p=Path(d)/"fault.lsrk"
    p.write_text(source)
    # A changed loop bound can prevent a test from ever returning.
    # Limit each child individually, including the compiled test program.
    soft, hard = resource.getrlimit(resource.RLIMIT_CPU)
    if soft == resource.RLIM_INFINITY or soft > 30:
        resource.setrlimit(resource.RLIMIT_CPU, (30, hard))
    result=subprocess.run([os.environ["LASER"],"run",p,"--entry","seam_check"],
                          text=True,capture_output=True)
    print(count,private,result.stdout[-300:],result.stderr[-300:])
    if result.returncode or result.stdout.strip()!="0":
        sys.exit(1)

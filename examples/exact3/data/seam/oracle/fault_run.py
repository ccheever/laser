"""Compile and run a focused check for kmutate. The main check runs all three arms."""
from fault import focus
import os, re, sys, subprocess, tempfile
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
    result=subprocess.run([os.environ["LASER"],"run",p,"--entry","seam_check"],
                          text=True,capture_output=True)
    print(count,private,result.stdout[-300:],result.stderr[-300:])
    if result.returncode or result.stdout.strip()!="0":
        sys.exit(1)

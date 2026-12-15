"""Test for the named dependency before trying a minimal consumer.

Arguments stand for table IDs. The kernel README reserves names only.
If the dependency lands, stop and inspect its actual ABI.
"""
from pathlib import Path
import os
import re
import subprocess

here = Path(__file__).resolve().parent
kernel = here.parents[3] / "kernel/style"
interface = (kernel / "README.md").read_text()
names = set()
for source in kernel.rglob("*.lsrk"):
    names.update(re.findall(r"^\s*(?:pub\s+)?fn\s+(\w+)", source.read_text(), re.M))
for path in sorted(here.glob("*.lsrk")):
    name = re.search(r"return (ks_\w+)\(", path.read_text())[1]
    if name not in interface or name in names:
        raise SystemExit(f"Revisit {path.name} for the current interface of {name}")
    result = subprocess.run([os.environ["LASER"], "check", path.name], cwd=here,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    print(result.stdout, end="")
    assert result.returncode and name in result.stdout

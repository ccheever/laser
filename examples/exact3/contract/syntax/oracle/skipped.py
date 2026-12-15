"""Run each omitted entry in isolation with core file output disabled."""
from pathlib import Path
import resource
import subprocess

resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
control=subprocess.run(["./generated","48","0"],stdout=subprocess.PIPE,check=True)
for line in Path("skips.txt").read_text().splitlines():
    index,name=line.split()
    result=subprocess.run(["./generated","48",index],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    Path(f"skip_{index}.log").write_text(result.stdout)
    assert result.returncode!=0 and f"omitted {name}" in result.stdout.splitlines(),name
    assert "panicked at" in result.stdout and ("different input" in result.stdout or "paired_installed/lib/" in result.stdout),name
    print("Rejected omission",name)

"""Run exactly the selected module's fast tests or the whole frozen K suite."""
from pathlib import Path
import os
import re
import shutil
import subprocess
import sys
import tempfile

from render import replay

with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as temp:
    dest = Path(temp)
    name = os.environ.get("RESIDENT_FAST")
    if name == "tickets.lsrk":
        source = Path(name).read_text()
        tests = Path("oracle/index_tests.lsrk").read_text()
    elif name == "auth.lsrk":
        shutil.copyfile(Path(os.environ["RESIDENT_SESSION"])/"types.lsrk",dest/"types.lsrk")
        source = Path(name).read_text()
        tests = "\n".join(re.findall(r"^pub fn test_ses_resident_auth_\d+\(\).*?(?=\n\n)",replay(),re.S|re.M))
    else:
        import run as audit
        audit.dest = dest
        source = audit.stage()
        tests = Path("oracle/registry_tests.lsrk").read_text() if name == "registry.lsrk" else replay()
    (dest/"fault.lsrk").write_text(source+"\n"+tests)
    subprocess.run([os.environ["LASER"],"build","fault.lsrk","--target=wasm32",
                    "--release","--lean","-o","fault.wasm"],cwd=dest,check=True)
    count = subprocess.check_output(["node",Path("oracle/wasm.js").resolve(),"fault.wasm"],
                                    cwd=dest,timeout=8)
    assert int(count) == tests.count("pub fn test_") > 0

"""Replay the checked-in Rust oracle in kmutate's isolated source copy."""
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

def joined():
    return "".join(re.sub(r"(?m)^from .*\n","",Path(f).read_text())+"\n"
                   for f in Path("order").read_text().splitlines())

if __name__=="__main__":
    raw=joined()
    tests=Path("oracle/vectors.lsrk").read_text()+"\n"+Path("oracle/private.lsrk").read_text()
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as work:
        source=Path(work)/"cases.lsrk"
        source.write_text(raw+tests)
        passed=json.loads(subprocess.check_output([os.environ["LASER"],"test",source,"--json"],text=True))
        assert passed["ok"] and passed["passed"]==tests.count("pub fn test_")
        assert set(passed["arms"])=={"native-o3","native-asan-ubsan","pilot"}
        print(passed["passed"], "cases")

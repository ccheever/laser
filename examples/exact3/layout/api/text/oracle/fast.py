"""Run just the selected K fixtures on a private Wasm build for kmutate."""
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile


def fixture(name):
    if name == "owner":
        import owner
        return owner.tests()
    if name == "paged":
        return "".join(Path("oracle",p+".lsrk").read_text() for p in ("span","paged","paged_tests"))
    assert name == "span"
    return Path("oracle/span.lsrk").read_text()+Path("oracle/span_tests.lsrk").read_text()


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as work:
        source=fixture(sys.argv[1])
        path=Path(work,"fast.lsrk")
        if "--all" in sys.argv:
            path.write_text(source)
            subprocess.run([os.environ["LASER"],"test",path,"--native-timeout-ms","30000"],check=True)
        else:
            names=re.findall(r"pub fn (test_\w+)\(",source)
            assert names
            path.write_text(source.replace("pub fn test_", "@export_abi\npub fn test_"))
            wasm=path.with_suffix(".wasm")
            subprocess.run([os.environ["LASER"],"build",path,"--target=wasm32","--dev",
                            "--force-all-checks","-o",wasm],check=True)
            subprocess.run(["node","oracle/witness.mjs",wasm,"--positive",*names],timeout=30,check=True)

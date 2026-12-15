"""The wake and index sweep needs no startup or host bindings."""
from pathlib import Path
import os,subprocess
from generate import trace_tests
from render import wake_tests
src="\n".join(Path(p).read_text() for p in ("wake.lsrk","channel.lsrk"))
src+="\n"+wake_tests(Path("oracle/wake.tsv").read_text())+trace_tests(Path("oracle/trace.tsv").read_text())
if os.getenv("SES_STARTUP"):
    import shutil
    shutil.copy(os.environ["SES_STARTUP"],"types.lsrk")
    shutil.copy("vendor/base/text.lsrk","text.lsrk")
    src=Path("startup.lsrk").read_text()+"\n"+src+Path("oracle/startup_tests.lsrk").read_text()+Path("oracle/diagnostics.lsrk").read_text()
Path("mutation.lsrk").write_text(src)
subprocess.run([os.environ["LASER"],"build","mutation.lsrk","--release","--lean","--target=wasm32","-o","mutation.wasm"],check=True)
assert int(subprocess.check_output(["node","oracle/wasm.js","mutation.wasm"]))==src.count("pub fn test_")

"""Fast channel sweep. Use only the committed channel replay and its vectors."""
from pathlib import Path
import os, shutil, subprocess
from assembly import assemble, stage_imports
from generate import trace_tests

stage_imports(Path(os.environ["SES_STARTUP"]).parent, Path.cwd())
shutil.copy("vendor/base/text.lsrk", "text.lsrk")
src = assemble() + trace_tests(Path("oracle/trace.tsv").read_text())
Path("channel_cases.lsrk").write_text(src)
subprocess.run([os.environ["LASER"], "build", "channel_cases.lsrk", "--release",
                "--lean", "--target=wasm32", "-o", "channel_cases.wasm"], check=True)
n = subprocess.check_output(["node", "oracle/wasm.js", "channel_cases.wasm"])
assert int(n) == src.count("pub fn test_")

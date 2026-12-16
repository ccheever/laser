"""SES_STARTUP points to types.lsrk in the lead's session directory."""
from pathlib import Path
import os, shutil, subprocess
from assembly import assemble, stage_imports
from render import replay

stage_imports(Path(os.environ["SES_STARTUP"]).parent, Path.cwd())
shutil.copy("vendor/base/text.lsrk", "text.lsrk")
src = assemble() + replay()
Path("mutation.lsrk").write_text(src)
subprocess.run([os.environ["LASER"],"build","mutation.lsrk","--release","--lean","--target=wasm32","-o","mutation.wasm"],check=True)
assert int(subprocess.check_output(["node","oracle/wasm.js","mutation.wasm"]))==src.count("pub fn test_")

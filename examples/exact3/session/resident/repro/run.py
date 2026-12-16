"""Show one resident boundary. Preserve the compiler or test exit code."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

here = Path(__file__).resolve().parent
group = here.parent
sys.path.insert(0, str(group.parent/"oracle"))
from combined import assemble
sys.path.insert(0, str(group/"oracle"))
from join_stage import stage, RESIDENT

name, = sys.argv[1:]
assert name in {"factory", "history", "selection", "fixture", "notes"}
case = name + ".lsrk"
cmd = "test" if name != "factory" else "check"
os.chdir(group.parent)
with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as tmp:
    dest = Path(tmp)
    if name in ("factory", "fixture"):
        shutil.copyfile(here/case, dest/case)
    else:
        groups = json.loads((group/"joined.json").read_text())["groups"]
        root, _ = stage(group.parent, tmp, groups, set(groups)==RESIDENT)
        os.chdir(root)
        assemble(groups, dest, {})
        (dest/case).write_text((dest/"session.lsrk").read_text()+"\n"+(here/case).read_text())
    sys.exit(subprocess.call([os.environ["LASER"], cmd, case], cwd=dest))

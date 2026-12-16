"""Extract the inline group's guard traversal and its K lease adapter."""
from pathlib import Path
import shutil
import sys

from production import module, shared, syntax

out = Path(sys.argv[1]).resolve()
body = syntax(out, ("lex", "tree", "members", "walk", "normalize", "inline"))
body += (shared/"guard_kernel.lsrk").read_text()
module(out/"guard_kernel.lsrk", body, {"cs_guard_query"})
for name in ("document.lsrk", "guard.lsrk"):
    shutil.copyfile(shared/name, out/name)

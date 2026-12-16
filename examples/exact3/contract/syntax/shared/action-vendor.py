"""Build the K-only checked action and hygiene modules for lease users."""
from pathlib import Path
import shutil
import sys

from production import module, shared, syntax

out = Path(sys.argv[1]).resolve()
body = syntax(out, ("lex", "tree", "members", "walk", "substitute"))
body += (shared/"action_kernel.lsrk").read_text()
module(out/"action_kernel.lsrk", body, {"cs_action_kernel"})
for name in ("document.lsrk", "expanded.lsrk", "action_roots.lsrk"):
    shutil.copyfile(shared/name, out/name)

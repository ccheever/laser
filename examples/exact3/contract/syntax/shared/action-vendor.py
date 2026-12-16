"""Build the K-only derive, checked action and hygiene modules for lease users."""
from pathlib import Path
import shutil
import sys

from production import module, shared, syntax

out = Path(sys.argv[1]).resolve()
body = syntax(out, ("lex", "tree", "members", "walk", "substitute"))
body += (shared/"action_kernel.lsrk").read_text()
body += (shared/"derive_kernel.lsrk").read_text()
module(out/"action_kernel.lsrk", body, {"cs_action_kernel", "cs_local_action_kernel", "cs_derive_kernel"})
for name in ("document.lsrk", "expanded.lsrk", "action_roots.lsrk", "derive.lsrk", "expand_views.lsrk", "calls.lsrk"):
    shutil.copyfile(shared/name, out/name)

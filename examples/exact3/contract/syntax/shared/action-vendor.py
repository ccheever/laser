"""Build the K-only derive, checked action and hygiene modules for lease users."""
from pathlib import Path
import shutil
import sys

from production import module, shared, syntax

out = Path(sys.argv[1]).resolve()
body = syntax(out, ("lex", "tree", "members", "walk", "substitute"))
# Bind the private row allocator to the lease-aware implementation.
# No other substitution user has to keep the input prefix published.
assert body.count("fn cs_su_shallow(") == 1
body = body.replace("fn cs_su_shallow(", "fn cs_ac_copy(")
body += (shared/"action_kernel.lsrk").read_text()
body += (shared/"derive_kernel.lsrk").read_text()
module(out/"action_kernel.lsrk", body, {"cs_action_kernel", "cs_local_action_kernel", "cs_derive_kernel"})
for name in ("document.lsrk", "expanded.lsrk", "action_roots.lsrk", "derive.lsrk", "calls.lsrk"):
    shutil.copyfile(shared/name, out/name)

# Scope, substitution and lifting share private frame types. Publish a
# single K sibling so callers need only the stable expansion entry points.
stages = ("expand_views", "expand_bindings", "expand_lift", "expand_actions", "expand_requests")
(out/"expand_views.lsrk").write_text("\n".join((shared/(stage+".lsrk")).read_text() for stage in stages))

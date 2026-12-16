"""Assemble the production grammar and normalizer beside the lease API."""
from pathlib import Path
import shutil
import sys

from production import module, shared, syntax

out = Path(sys.argv[1]).resolve()
body = syntax(out, ("lex", "tree", "members", "walk", "cursor", "expr",
                    "decl", "view", "steps", "normalize"))
body += (shared/"attribute.lsrk").read_text()
for part in ("calls", "duplicates", "functions", "slate", "members", "inputs", "sections", "nodes", "states", "matches", "headings",
             "routes", "resources", "endpoints", "api", "collections", "writes", "tasks", "properties", "keyframes", "styles", "colours", "vnext", "kernel"):
    body += (shared/f"source_{part}.lsrk").read_text()
module(out/"grammar.lsrk", body, {"cs_source_kernel", "cs_normalize_merged"})
for name in ["document.lsrk", "source.lsrk"]:
    shutil.copyfile(shared/name, out/name)

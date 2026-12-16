"""Resolve the additional imports exactly once beside PLAN's private types."""
from pathlib import Path
import re
from join import library

providers = ("rotation", "convex", "mesh", "geometry", "bodies", "broad", "terrain")
def joined(extra=""):
    code = library(groups=providers,extra=extra)
    for path in sorted(Path("mesh/exchange").glob("*.lsrk")):
        for line in path.read_text().splitlines(keepends=True):
            if not line.startswith("from "):
                code += line
                continue
            module, names = re.fullmatch(r'from "(\w+.lsrk)" import (.+)', line.strip()).groups()
            source = (Path("shared")/module).read_text()
            for name in names.split(", "):
                assert re.search(r"^pub (fn|record) "+name+r"\b",source,re.M), name
            if not re.search(r"^pub record "+names.split(",")[0]+r":",code,re.M):
                code += re.sub(r"(?m)^pub (?=fn [^\n]+Arena\[)", "", source)+"\n"
    return code

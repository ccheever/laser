"""Join our sources and the transitive closure of their base 006 calls."""
from pathlib import Path
import re
import sys

names = Path("order").read_text().split()
app = "\n".join(Path(f"{name}.lsrk").read_text() for name in names)
app += "".join("\n" + Path(extra).read_text() for extra in sys.argv[1:])
# Strip module imports, suppress unrelated ABI exports and normalize the
# digest module's two-space indentation only in the build output.
items = {}
for path in sorted(Path("vendor/base").glob("*.lsrk")):
    src = path.read_text()
    if path.stem == "digest":
        src = re.sub(r"^(  )+", lambda m: "\t" * (len(m[0]) // 2), src, flags=re.M)
    src = re.sub(r"^(?:from |@export_abi).*\n", "", src, flags=re.M)
    for block in re.split(r"(?=^(?:pub )?(?:fn|const|record) )", src, flags=re.M):
        decl = re.match(r"(?:pub )?(?:fn|const|record) (\w+)", block)
        if decl:
            name = decl[1]
            assert name not in items, name
            items[name] = re.sub(r"^pub ", "", block)

used = set()
pending = [app]
while pending:
    for name in re.findall(r"\b\w+\b", pending.pop()):
        if name in items and name not in used:
            used.add(name)
            pending.append(items[name])
joined = "\n".join([block for name, block in items.items() if name in used] + [app])
symbols = re.findall(r"^(?:pub )?(?:fn|const|record|sum|owner) (\w+)", joined, re.M)
assert len(symbols) == len(set(symbols)), "duplicate K symbol"
print(joined)

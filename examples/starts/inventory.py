"""Surface cost and identities for the two frozen versions."""
import hashlib
from pathlib import Path
import re
import tempfile

from replay import HERE, LANES, overlay


def count(src):
    # Same lexical approximation as LLP 0049. Include assembly operands.
    code = re.sub(r"(?m)^[ \t]*(?://|#|;).*", "", src)
    return len(re.findall(r"\w+|==|!=|>=|<=|->|<<|>>|[^\s\w\x22]", code))


def measure(name,folder):
    files = [p for p in sorted(folder.glob("*.py")) if "test" not in p.name and "bench" not in p.name]
    lines = sum(len(p.read_bytes().splitlines()) for p in files)
    public = folder/"public.src"
    h = hashlib.sha256()
    for p in files+[public,folder/"bad.src"]:
        h.update(p.name.encode()+b"\0"+p.read_bytes()+b"\0")
    print(name, count(public.read_text()), lines, h.hexdigest(), sep=",")


if __name__=="__main__":
    k = (HERE.parent/"ibex3/bytecode/carry.lsrk").read_text()
    k += (HERE.parent/"alternate/carried.lsrk").read_text().replace("x2","x9").replace("ca030042","ca030129")
    k += (HERE.parent/"alternate/compose.lsrk").read_text()
    print("version,public_tokens,tool_lines,sha256")
    print("K",count(k),"","",sep=",")
    print("K excluding inline asm",count(re.sub(r"(?m)^  unsafe asm.*","",k)),"","",sep=",")
    for design in LANES:
        measure(design,HERE/design)
        with tempfile.TemporaryDirectory() as tmp:
            measure(design+" revised",overlay(HERE/design, Path(tmp)))
